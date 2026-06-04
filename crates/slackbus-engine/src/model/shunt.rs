//! Shunt element.

use crate::index::BusIdx;

/// A fixed shunt (constant admittance to ground), folded into the Y-bus diagonal.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Shunt {
    /// Bus this shunt is attached to.
    pub bus: BusIdx,
    /// Shunt conductance at 1 pu voltage (MW). Positive = consumes real power.
    pub gs_mw: f64,
    /// Shunt susceptance at 1 pu voltage (MVAr). Positive = capacitive (injects reactive).
    pub bs_mvar: f64,
    /// `true` when the shunt participates in the power-flow equations.
    pub in_service: bool,
}
