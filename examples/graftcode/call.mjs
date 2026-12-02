// Talk to the official local Graftcode Gateway through its MCP endpoint.
const endpoint = new URL(process.argv[2] || 'http://127.0.0.1:19733/mcp');
let session;
let version;
async function request(id, method, params) {
  const response = await fetch(endpoint, {
    method: 'POST',
    headers: { 'content-type': 'application/json', accept: 'application/json, text/event-stream',
      ...(session && {'Mcp-Session-Id':session}), ...(version && {'MCP-Protocol-Version':version}) },
    body: JSON.stringify({jsonrpc:'2.0', id, method, params}),
    signal: AbortSignal.timeout(15000),
  });
  if (!response.ok) throw new Error('Gateway HTTP ' + response.status);
  session = response.headers.get('Mcp-Session-Id') || session;
  const body = await response.text();
  if (id === undefined && !body.trim()) return;
  const sse = body.split(/\r?\n/).find(line => line.startsWith('data:'));
  const reply = JSON.parse(sse ? sse.slice(5).trim() : body);
  if (reply.error || reply.result?.isError) throw new Error(JSON.stringify(reply));
  return reply.result;
}
const init = await request(1, 'initialize', {protocolVersion:'2025-06-18', capabilities:{}, clientInfo:{name:'smavgs-demo',version:'0.1.0'}});
version = init.protocolVersion;
await request(undefined, 'notifications/initialized', {});
const list = await request(2, 'tools/list', {});
const tool = list.tools.find(t => /brief$/i.test(t.name) || /SmavgsDemo.*brief/i.test(t.name));
if (!tool) throw new Error('The Gateway did not advertise SmavgsDemo.brief');
const result = await request(3, 'tools/call', {name:tool.name,arguments:{budget:100}});
console.log(JSON.stringify({tool:tool.name,result}, null, 2));
