//! 🧪️ remodeling editor integration tests: every law that drives the play app through its command dispatch.

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

#[path = "."]
pub mod examples {
    #[path = "."]
    pub mod synthetic_orbit {
        #[cfg(test)]
        #[path = "../../🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🛰️synthetic-orbit/🧪️tests/🧩️example/🦀️.rs"]
        mod tests;
    }
}
#[path = "."]
pub mod editor {
    #[path = "."]
    pub mod remodeling {
        #[cfg(test)]
        #[path = "../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs"]
        pub(crate) mod unit_tests;
    }
}
