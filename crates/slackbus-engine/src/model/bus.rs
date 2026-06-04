//! Bus element.

/// One bus (node) of the network.
///
/// A bus carries no *role* (PQ/PV/Slack) — that is derived at solve time from
/// the generators and external grids attached to it (pandapower convention).
/// `#[non_exhaustive]` keeps the door open for later fields (zone, area, …)
/// without a breaking change.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Bus {
    /// User-facing identifier from the source file (`.m` / JSON). Need not be
    /// contiguous or sorted; the engine works in table positions internally.
    pub external_id: u32,
    /// Nominal voltage (kV). Informational in v0.1.
    pub vn_kv: f64,
    /// Initial voltage magnitude (pu) used as the NR starting point.
    pub vm_init: f64,
    /// Initial voltage angle (degrees).
    pub va_init_deg: f64,
    /// Optional human-readable name.
    pub name: Option<String>,
}
