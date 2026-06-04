//! Generator element.

use crate::index::BusIdx;

/// A generator. Holds the bus to PV unless it is the slack source (an
/// [`ExtGrid`](crate::ExtGrid) takes precedence in role derivation).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Gen {
    /// Bus this generator is attached to.
    pub bus: BusIdx,
    /// Scheduled real-power output (MW).
    pub p_mw: f64,
    /// Initial reactive-power output (MVAr); the solver overrides this at PV buses.
    pub q_mvar: f64,
    /// Voltage setpoint (pu) enforced at the PV bus.
    pub vm_pu: f64,
    /// Lower reactive limit (MVAr). `f64::NEG_INFINITY` when the source is silent.
    pub qmin_mvar: f64,
    /// Upper reactive limit (MVAr). `f64::INFINITY` when the source is silent.
    pub qmax_mvar: f64,
    /// `true` when the generator contributes to the power-flow equations.
    pub in_service: bool,
}
