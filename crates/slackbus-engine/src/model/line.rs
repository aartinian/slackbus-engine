//! Line element.

use crate::index::BusIdx;

/// A transmission line, modelled as a π-section in per-unit on the system base.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Line {
    /// From-end bus.
    pub from_bus: BusIdx,
    /// To-end bus.
    pub to_bus: BusIdx,
    /// Series resistance (pu).
    pub r_pu: f64,
    /// Series reactance (pu).
    pub x_pu: f64,
    /// Total line-charging susceptance (pu), split B/2 at each end.
    pub b_pu: f64,
    /// `true` when the line participates in the power-flow equations.
    pub in_service: bool,
}
