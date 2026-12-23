//! 🔮️ Independent artifact-owned oracle provider with only its own standards.

#[path = "."]
pub mod standards {
    #[path = "."]
    pub mod v_r12 {
        #[path = "."]
        pub mod subsets {
            #[path = "."]
            pub mod header {
                #[path = "../🏅️standards/🔖️r12/🪆️subsets/📰️header/🔮️oracles/🦀️.rs"]
                mod component;
                pub use component::*;
            }
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🖊️drawing/🦀️.rs"]
mod drawing_reader;
