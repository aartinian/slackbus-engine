//! Crate-level error type.

/// Errors returned while **building or validating** a [`Network`](crate::Network).
///
/// Numerical breakdowns inside the solve loop (singular Jacobian, exhausted
/// iteration budget) are *not* errors — they are reported via
/// [`Solution::converged`](crate::Solution) set to `false`. This split keeps
/// "the input was malformed" distinct from "the iteration did not settle".
#[derive(thiserror::Error, Debug, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// `base_mva` is not strictly positive or is not finite.
    #[error("base_mva must be positive and finite, got {0}")]
    InvalidBaseMva(f64),

    /// Two buses share the same `external_id`.
    #[error("duplicate bus external_id {0}")]
    DuplicateBusId(u32),

    /// An element references a bus position that does not exist in `Network::bus`.
    #[error("{kind} at index {index} references unknown {ref_kind} index {bus}")]
    UnknownBusRef {
        /// Element-table type that holds the dangling reference (`"Line"`, `"Gen"`, …).
        kind: &'static str,
        /// Position of the offending element within its table.
        index: usize,
        /// Which field held the bad reference (`"from_bus"`, `"hv_bus"`, …).
        ref_kind: &'static str,
        /// The out-of-range bus position that was referenced.
        bus: usize,
    },

    /// No in-service `ExtGrid` in the network (nothing to act as the slack source).
    #[error("network has no in-service ExtGrid (slack source)")]
    NoSlackBus,

    /// A generator declares `qmin_mvar > qmax_mvar`.
    #[error("Gen at index {index} has qmin {qmin} > qmax {qmax}")]
    InvalidGenQLimits {
        /// Position of the generator within `Network::gen`.
        index: usize,
        /// The lower reactive limit (MVAr).
        qmin: f64,
        /// The upper reactive limit (MVAr).
        qmax: f64,
    },

    /// A numeric field that must be finite is NaN or ±∞ (qmin/qmax may be ±∞).
    #[error("{kind} at index {index} field `{field}` is not finite")]
    NonFiniteField {
        /// Element-table type holding the field.
        kind: &'static str,
        /// Position of the element within its table.
        index: usize,
        /// Name of the non-finite field.
        field: &'static str,
    },

    /// A branch has zero impedance (`r = x = 0`); model it as a Switch (post-v0.1) instead.
    #[error("{kind} at index {index} has zero impedance")]
    ZeroImpedance {
        /// `"Line"` or `"Trafo"`.
        kind: &'static str,
        /// Position of the element within its table.
        index: usize,
    },
}
