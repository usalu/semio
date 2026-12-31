//! 📚️ remodeling examples: the demo document and the synthetic-orbit capture.

extern crate semio_os_kernel as protocol;

#[path = "."]
pub mod examples {
    #[path = "../../🧱️components/🦀️.rs"]
    pub mod components;
    #[path = "."]
    pub mod demo {
        #[path = "../../🎬️demo/🦀️.rs"]
        mod component;
        pub use component::*;
        #[cfg(test)]
        #[path = "../../🎬️demo/🧪️tests/🧩️example/🦀️.rs"]
        mod tests;
    }
    #[path = "."]
    pub mod synthetic_orbit {
        #[path = "../../🛰️synthetic-orbit/🦀️.rs"]
        mod component;
        pub use component::*;
    }
}
