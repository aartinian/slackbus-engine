//! Network model: element value types and the `Network` aggregate.
//!
//! A [`Network`] is a set of parallel element tables (`Vec<Bus>`, `Vec<Line>`,
//! …). New element types in later versions extend the struct without breaking
//! callers, because it is `#[non_exhaustive]`. Construction is *only* possible
//! through [`NetworkBuilder`](crate::NetworkBuilder) (added in the next task),
//! which runs validation.

mod bus;
mod ext_grid;
mod generator;
mod line;
mod load;
mod shunt;
mod trafo;

pub use bus::Bus;
pub use ext_grid::ExtGrid;
pub use generator::Gen;
pub use line::Line;
pub use load::Load;
pub use shunt::Shunt;
pub use trafo::Trafo;

/// A complete network: the system base plus every element table.
///
/// Obtain one through [`NetworkBuilder`](crate::NetworkBuilder). The fields are
/// public for read access and bulk iteration (the solver walks `net.line`,
/// `net.gen`, …), but the type is `#[non_exhaustive]`, so it can only be
/// *constructed* inside this crate — callers go through the builder, which
/// guarantees the tables are validated and the `BusIdx` references are in range.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Network {
    /// System base power (MVA). Per-unit conversions divide by this.
    pub base_mva: f64,
    /// Bus table.
    pub bus: Vec<Bus>,
    /// Line table.
    pub line: Vec<Line>,
    /// Two-winding transformer table.
    pub trafo: Vec<Trafo>,
    /// Generator table. (Named `generator`, not `gen`, because `gen` is a
    /// reserved keyword in Rust 2024.)
    pub generator: Vec<Gen>,
    /// External-grid (slack source) table.
    pub ext_grid: Vec<ExtGrid>,
    /// Load table.
    pub load: Vec<Load>,
    /// Shunt table.
    pub shunt: Vec<Shunt>,
}
