//! Local, verifiable archives and context for humans and agents.
pub const CREDIT: &str =
    "Smavgs by Super ii · superii.site · Created by Aegis Wizard (Roman Mataru)";
pub const CREATOR_URL: &str = "https://x.com/XTeamPal";
pub mod archive;
pub mod common;
pub mod context;
pub mod contract;
mod history;
pub mod ledger;
pub mod server;
pub mod transport;
mod worker;
