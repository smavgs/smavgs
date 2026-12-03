//! Local, verifiable archives and context for humans and agents.
pub const CREDIT: &str = "Smavgs by Super ii · superii.site · Created by Avi";
pub const CREATOR_URL: &str = "https://x.com/XTeamPal";
pub mod archive;
pub mod common;
pub mod context;
pub mod contract;
mod history;
pub mod ledger;
pub mod scan;
pub mod server;
pub mod transport;
pub mod trial;
mod worker;

/// Locate Python inside a portable distribution, including when launched through a symlink.
pub fn bundled_python() -> Option<std::path::PathBuf> {
    let executable = std::env::current_exe().ok()?.canonicalize().ok()?;
    let python = executable.parent()?.join("libexec/python/bin/python3");
    python.is_file().then_some(python)
}
