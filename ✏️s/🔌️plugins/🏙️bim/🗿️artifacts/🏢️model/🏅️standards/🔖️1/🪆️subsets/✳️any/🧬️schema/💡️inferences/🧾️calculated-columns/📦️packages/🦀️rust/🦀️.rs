//! 🧾️ calculated columns of `semio-s-artifact-bim-model` — a path-preserving carve of the artifact root mounts.

#[path = "."]
pub mod standards {
    #[path = "."]
    pub mod v1 {
        #[path = "."]
        pub mod subsets {
            #[path = "."]
            pub mod any {
                #[path = "."]
                pub mod schema {
                    #[path = "."]
                    pub mod inferences {
                        #[path = "."]
                        pub mod calculated_columns {
                            #[path = "../../🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[cfg(test)]
                            #[path = "../../🧪️tests/🔬️unit/🦀️.rs"]
                            mod tests;
                        }
                    }
                }
            }
        }
    }
}
