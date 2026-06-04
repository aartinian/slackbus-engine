//! `slackbus-engine` — a numerical engine for steady-state AC power-flow analysis.

mod error;
mod index;

pub use error::Error;
pub use index::{BusIdx, ExtGridIdx, GenIdx, LineIdx, LoadIdx, ShuntIdx, TrafoIdx};
