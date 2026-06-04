//! Typed index newtypes for cross-table references.
//!
//! A [`BusIdx`] is just a `usize` position into `Network::bus`, but wrapping it
//! in a distinct type means the compiler will not let you accidentally use a
//! `LineIdx` where a `BusIdx` is required. The wrapped value is `pub(crate)`,
//! so only this crate can construct an index — downstream code receives them
//! from builder/accessor methods and passes them back, never inventing one.

/// Generate an index newtype with the standard derives and a crate-only constructor.
///
/// `$name` is the type (e.g. `BusIdx`); `$doc` documents what it indexes.
macro_rules! define_index_type {
    ($name:ident, $doc:literal) => {
        #[doc = $doc]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(pub(crate) usize);

        impl $name {
            /// Construct an index. Crate-internal: positions come from the builder.
            // `new` is wired up by `NetworkBuilder` in Task 5; unused until then.
            #[allow(dead_code)]
            pub(crate) const fn new(i: usize) -> Self {
                Self(i)
            }

            /// The underlying table position.
            #[must_use]
            pub const fn index(self) -> usize {
                self.0
            }
        }
    };
}

define_index_type!(
    BusIdx,
    "Position of a [`Bus`](crate::Bus) within `Network::bus`."
);
define_index_type!(
    LineIdx,
    "Position of a [`Line`](crate::Line) within `Network::line`."
);
define_index_type!(
    TrafoIdx,
    "Position of a [`Trafo`](crate::Trafo) within `Network::trafo`."
);
define_index_type!(
    GenIdx,
    "Position of a [`Gen`](crate::Gen) within `Network::gen`."
);
define_index_type!(
    ExtGridIdx,
    "Position of an [`ExtGrid`](crate::ExtGrid) within `Network::ext_grid`."
);
define_index_type!(
    LoadIdx,
    "Position of a [`Load`](crate::Load) within `Network::load`."
);
define_index_type!(
    ShuntIdx,
    "Position of a [`Shunt`](crate::Shunt) within `Network::shunt`."
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_roundtrips_and_is_copy() {
        let a = BusIdx::new(3);
        let b = a; // Copy: `a` is still usable after this
        assert_eq!(a.index(), 3);
        assert_eq!(a, b);
    }

    #[test]
    fn distinct_types_are_not_interchangeable() {
        // This is a compile-time guarantee; here we just confirm equality works
        // within a type. (A LineIdx cannot be compared to a BusIdx — that would
        // not compile, which is the whole point.)
        assert_eq!(LineIdx::new(1), LineIdx::new(1));
        assert_ne!(LineIdx::new(1), LineIdx::new(2));
    }
}
