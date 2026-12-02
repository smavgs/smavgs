use crate::common::bounded;
use crate::server::{rpc_error, Server, FRAME};
use anyhow::Result;
use axum::{
    body::Bytes,
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        DefaultBodyLimit, Request, State,
    },
    http::{HeaderMap, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
    Router,
};
use futures_util::SinkExt;
use serde_json::{json, Value};
use std::{
    net::{Ipv4Addr, SocketAddrV4},
    sync::Arc,
};
use tokio::sync::Semaphore;

#[derive(Clone)]
struct Host {
    server: Arc<Server>,
    capacity: Arc<Semaphore>,
    port: u16,
}
async fn origin(State(host): State<Host>, req: Request, next: Next) -> Response {
    let headers = req.headers();
    let localhost = format!("localhost:{}", host.port);
    let ip = format!("127.0.0.1:{}", host.port);
    let local = |s: &str| s == localhost || s == ip;
    if !headers
        .get("host")
        .and_then(|h| h.to_str().ok())
        .is_some_and(local)
    {
        return StatusCode::FORBIDDEN.into_response();
    }
    if let Some(o) = headers.get("origin") {
        if !o
            .to_str()
            .ok()
            .and_then(|s| s.strip_prefix("http://"))
            .is_some_and(local)
        {
            return StatusCode::FORBIDDEN.into_response();
        }
    }
    next.run(req).await
}
fn json_reply(value: Value) -> Response {
    ([("content-type", "application/json")], value.to_string()).into_response()
}
async fn status(State(h): State<Host>) -> Response {
    json_reply(
        json!({"ready":true,"version":env!("CARGO_PKG_VERSION"),"registered_contracts":usize::from(h.server.module.is_some()),"indexed_files":h.server.index.files.len()}),
    )
}
async fn brief(State(h): State<Host>) -> Response {
    json_reply(h.server.catalog())
}
async fn dispatch(
    h: Host,
    bytes: Vec<u8>,
    mcp: bool,
    packed: bool,
    compress: bool,
    transport: &'static str,
) -> Result<Option<Vec<u8>>> {
    let lease = h.capacity.try_acquire_owned()?;
    let s = h.server;
    tokio::task::spawn_blocking(move || {
        let _lease = lease;
        let input_bytes = bytes.len();
        let data = if packed {
            bounded(zstd::stream::read::Decoder::new(&bytes[..])?, FRAME as u64)?
        } else {
            bytes
        };
        let reply = match serde_json::from_slice(&data) {
            Ok(v) => s.dispatch(&v, mcp),
            Err(_) => Some(rpc_error(&Value::Null, -32700, "invalid JSON")),
        };
        let Some(value) = reply else { return Ok(None) };
        let ok = value.get("error").is_none() && value["result"]["isError"] != true;
        let raw = serde_json::to_vec(&value)?;
        let encoded = if compress {
            zstd::stream::encode_all(&raw[..], 3)?
        } else {
            raw
        };
        if let Some(path) = &s.ledger {
            crate::ledger::wire(path, transport, ok, input_bytes, encoded.len())?;
        }
        Ok(Some(encoded))
    })
    .await?
}
async fn http(h: Host, headers: HeaderMap, body: Bytes, mcp: bool) -> Response {
    if !headers
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.split(';').next() == Some("application/json"))
    {
        return StatusCode::UNSUPPORTED_MEDIA_TYPE.into_response();
    }
    let packed = match headers
        .get("content-encoding")
        .and_then(|h| h.to_str().ok())
    {
        None | Some("identity") => false,
        Some("zstd") => true,
        _ => return StatusCode::UNSUPPORTED_MEDIA_TYPE.into_response(),
    };
    let compress = headers
        .get("accept-encoding")
        .and_then(|h| h.to_str().ok())
        .is_some_and(|s| s.split(',').any(|t| t.trim() == "zstd"));
    match dispatch(h, body.to_vec(), mcp, packed, compress, "http").await {
        Ok(Some(bytes)) if compress => (
            [
                ("content-type", "application/json"),
                ("content-encoding", "zstd"),
                ("vary", "Accept-Encoding"),
            ],
            bytes,
        )
            .into_response(),
        Ok(Some(bytes)) => (
            [
                ("content-type", "application/json"),
                ("vary", "Accept-Encoding"),
            ],
            bytes,
        )
            .into_response(),
        Ok(None) => StatusCode::ACCEPTED.into_response(),
        Err(_) => StatusCode::BAD_REQUEST.into_response(),
    }
}
async fn rpc(State(h): State<Host>, headers: HeaderMap, b: Bytes) -> Response {
    http(h, headers, b, false).await
}
async fn mcp(State(h): State<Host>, headers: HeaderMap, b: Bytes) -> Response {
    http(h, headers, b, true).await
}
async fn ws(State(h): State<Host>, upgrade: WebSocketUpgrade) -> Response {
    upgrade
        .max_message_size(FRAME)
        .on_upgrade(move |socket| socket_loop(h, socket))
}
async fn socket_loop(h: Host, mut ws: WebSocket) {
    while let Some(Ok(msg)) = ws.recv().await {
        let (data, packed) = match msg {
            Message::Text(s) => (s.as_bytes().to_vec(), false),
            Message::Binary(b) => (b.to_vec(), true),
            Message::Close(_) => {
                let _ = ws.flush().await;
                break;
            }
            Message::Ping(_) => {
                if ws.flush().await.is_err() {
                    break;
                }
                continue;
            }
            _ => continue,
        };
        let Ok(reply) = dispatch(h.clone(), data, false, packed, packed, "websocket").await else {
            break;
        };
        if let Some(body) = reply {
            let reply = if packed {
                Message::Binary(body.into())
            } else {
                let Ok(s) = String::from_utf8(body) else {
                    break;
                };
                Message::Text(s.into())
            };
            if ws.send(reply).await.is_err() {
                break;
            }
        }
    }
}
pub fn serve(server: Server, port: u16) -> Result<()> {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()?
        .block_on(async {
            let listener =
                tokio::net::TcpListener::bind(SocketAddrV4::new(Ipv4Addr::LOCALHOST, port)).await?;
            let address = listener.local_addr()?;
            let h = Host {
                server: Arc::new(server),
                capacity: Arc::new(Semaphore::new(8)),
                port: address.port(),
            };
            let app = Router::new()
                .route("/status", get(status))
                .route("/brief", get(brief))
                .route("/rpc", post(rpc).get(ws))
                .route("/mcp", post(mcp))
                .layer(DefaultBodyLimit::max(FRAME))
                .layer(middleware::from_fn_with_state(h.clone(), origin))
                .with_state(h);
            eprintln!("smavgs listening on http://{address}");
            axum::serve(listener, app).await?;
            Ok(())
        })
}
