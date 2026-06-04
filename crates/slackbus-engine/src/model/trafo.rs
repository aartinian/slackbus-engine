//! Two-winding transformer element.

use crate::index::BusIdx;

/// A two-winding transformer (MATPOWER off-nominal-tap π model).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Trafo {
    /// High-voltage-side bus (the tap side).
    pub hv_bus: BusIdx,
    /// Low-voltage-side bus.
    pub lv_bus: BusIdx,
    /// Series resistance (pu).
    pub r_pu: f64,
    /// Series reactance (pu).
    pub x_pu: f64,
    /// Magnetising/charging susceptance (pu).
    pub b_pu: f64,
    /// Off-nominal tap ratio. `0.0` is interpreted as `1.0` (MATPOWER convention).
    pub tap: f64,
    /// Phase shift (degrees, positive = leading).
    pub shift_deg: f64,
    /// `true` when the transformer participates in the power-flow equations.
    pub in_service: bool,
}
