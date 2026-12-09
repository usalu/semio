//! 🪞️ The mirrored module nest of this crate, kept out of the lib root so the root stays pure wiring.

pub use semio_s_artifact_stdio_json_io::io_registry;
#[path = "."]
pub mod standards {
    #[path = "."]
    pub mod v_rfc8259 {
        #[path = "."]
        pub mod subsets {
            #[path = "."]
            pub mod base {
                #[path = "."]
                pub mod schema {
                    pub use semio_s_artifact_stdio_json_schema_2::standards::v_rfc8259::subsets::base::schema::*;
                    pub use semio_s_artifact_stdio_json_schema::standards::v_rfc8259::subsets::base::schema::snapshot;
                    pub use semio_s_artifact_stdio_json_schema::standards::v_rfc8259::subsets::base::schema::inferences;
                    pub use semio_s_artifact_stdio_json_mutations::standards::v_rfc8259::subsets::base::schema::diff;
                    #[path = "."]
                    pub mod mutations {
                        pub use semio_s_artifact_stdio_json_mutations::standards::v_rfc8259::subsets::base::schema::mutations::*;
                        #[path = "."]
                        pub mod set_scalar {
                            pub use semio_s_artifact_stdio_json_mutations::standards::v_rfc8259::subsets::base::schema::mutations::set_scalar::*;
                            #[cfg(test)]
                            #[path = "../../../../../../../🧱️base/🧬️schema/🧬️mutations/🔢️set-scalar/🧪️tests/🔬️unit/🦀️.rs"]
                            pub mod tests;
                        }
                        #[cfg(test)]
                        #[path = "../../../../../../../🧱️base/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs"]
                        pub mod tests;
                        #[path = "."]
                        pub mod remove_array_element {
                            pub use semio_s_artifact_stdio_json_mutations::standards::v_rfc8259::subsets::base::schema::mutations::remove_array_element::*;
                            #[cfg(test)]
                            #[path = "../../../../../../../🧱️base/🧬️schema/🧬️mutations/📤️remove-array-element/🧪️tests/🔬️unit/🦀️.rs"]
                            pub mod tests;
                        }
                        #[path = "."]
                        pub mod insert_array_element {
                            pub use semio_s_artifact_stdio_json_mutations::standards::v_rfc8259::subsets::base::schema::mutations::insert_array_element::*;
                            #[cfg(test)]
                            #[path = "../../../../../../../🧱️base/🧬️schema/🧬️mutations/📥️insert-array-element/🧪️tests/🔬️unit/🦀️.rs"]
                            pub mod tests;
                        }
                        #[path = "."]
                        pub mod remove_member {
                            pub use semio_s_artifact_stdio_json_mutations::standards::v_rfc8259::subsets::base::schema::mutations::remove_member::*;
                            #[cfg(test)]
                            #[path = "../../../../../../../🧱️base/🧬️schema/🧬️mutations/🗑️remove-member/🧪️tests/🔬️unit/🦀️.rs"]
                            pub mod tests;
                        }
                        #[path = "."]
                        pub mod set_member {
                            pub use semio_s_artifact_stdio_json_mutations::standards::v_rfc8259::subsets::base::schema::mutations::set_member::*;
                            #[cfg(test)]
                            #[path = "../../../../../../../🧱️base/🧬️schema/🧬️mutations/✏️set-member/🧪️tests/🔬️unit/🦀️.rs"]
                            pub mod tests;
                        }
                    }
                }
                pub use semio_s_artifact_stdio_json_io::standards::v_rfc8259::subsets::base::io;
            }
            #[path = "."]
            pub mod geojson {
                #[path = "."]
                pub mod schema {
                    pub use semio_s_artifact_stdio_json_schema::standards::v_rfc8259::subsets::geojson::schema::*;
                    #[cfg(test)]
                    #[path = "../../../🦀️.rs"]
                    pub mod tests;
                }
                pub use semio_s_artifact_stdio_json_io::standards::v_rfc8259::subsets::geojson::io;
            }
            #[path = "."]
            pub mod i_json {
                #[path = "."]
                pub mod schema {
                    pub use semio_s_artifact_stdio_json_schema_2::standards::v_rfc8259::subsets::i_json::schema::*;
                    pub use semio_s_artifact_stdio_json_mutations_2::standards::v_rfc8259::subsets::i_json::schema::mutations;
                }
                pub use semio_s_artifact_stdio_json_io::standards::v_rfc8259::subsets::i_json::io;
            }
        }
    }
}
