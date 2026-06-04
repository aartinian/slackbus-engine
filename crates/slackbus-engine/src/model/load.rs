//! Load element.

use crate::index::BusIdx;

/// A constant-power load (PQ injection that subtracts from the bus).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Load {
    /// Bus this load is attached to.
    pub bus: BusIdx,
    /// Real power demand (MW).
    pub p_mw: f64,
    /// Reactive power demand (MVAr).
    pub q_mvar: f64,
    /// `true` when the load participates in the power-flow equations.
    pub in_service: bool,
}
