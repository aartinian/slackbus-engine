//! External grid (slack source) element.

use crate::index::BusIdx;

/// An external grid: an infinite bus that fixes voltage magnitude and angle and
/// absorbs the system power imbalance. Its presence makes a bus the slack.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ExtGrid {
    /// Bus this external grid is attached to.
    pub bus: BusIdx,
    /// Slack voltage magnitude (pu).
    pub vm_pu: f64,
    /// Slack voltage angle (degrees, usually 0).
    pub va_deg: f64,
    /// `true` when this slack source is active.
    pub in_service: bool,
}
