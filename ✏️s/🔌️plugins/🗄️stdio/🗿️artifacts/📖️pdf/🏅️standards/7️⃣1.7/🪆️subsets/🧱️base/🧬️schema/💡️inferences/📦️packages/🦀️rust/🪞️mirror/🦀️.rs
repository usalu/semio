//! 🪞️ The mirrored module nest of this crate, kept out of the lib root so the root stays pure wiring.

#[path = "."]
pub mod standards {
    #[path = "."]
    pub mod v1_7 {
        #[path = "."]
        pub mod subsets {
            #[path = "."]
            pub mod base {
                #[path = "."]
                pub mod modules {
                    pub use semio_s_artifact_stdio_pdf_lexer as lexer;
                    #[path = "../../../../../🔨️modules/🗜️filters/🦀️.rs"]
                    pub mod filters;
                    #[path = "../../../../../🔨️modules/🔐️encryption/🦀️.rs"]
                    pub mod encryption;
                }
                #[path = "."]
                pub mod schema {
                    #[path = "../../../../🧭️content-mapping/🦀️.rs"]
                    pub mod content_mapping;
                    pub use semio_s_artifact_stdio_pdf_diff::standards::v1_7::subsets::base::schema::stream_roles;
                    #[path = "."]
                    pub mod snapshot {
                        pub use semio_s_artifact_stdio_pdf_snapshot_2::standards::v1_7::subsets::base::schema::snapshot::*;
                        pub use semio_s_artifact_stdio_pdf_snapshot_2::standards::v1_7::subsets::base::schema::snapshot::*;
                        #[cfg(test)]
                        #[path="../../../../📸️snapshot/🧪️tests/♻️retirement/🦀️.rs"]
                        pub mod recursive_retirement_tests;
                    }
                    #[path = "."]
                    pub mod inferences {
                        #[path = "../../../🦀️.rs"]
                        mod component;
                        pub use component::*;
                        #[path = "."]
                        pub mod outline {
                            #[path = "../../../🧾outline/🦀️.rs"]
                            mod component;
                            pub use component::*;
                        }
                    }
                }
                #[path = "."]
                pub mod io {
                    #[path = "."]
                    pub mod sqlite {
                        #[path = "../../../../../🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs"]
                        pub mod snapshot;
                    }
                    pub use semio_s_artifact_stdio_pdf_model::standards::v1_7::subsets::base::io::error;
                    pub use semio_s_artifact_stdio_pdf_model::standards::v1_7::subsets::base::io::text_string;
                    #[path="../../../../../🚪️io/📦️foreign-artifacts/🦀️.rs"]
                    pub mod foreign_artifacts;
                    #[path = "."]
                    pub mod text {
                        #[path = "."]
                        pub mod snapshot {
                            pub use semio_s_artifact_stdio_pdf_snapshot_2::standards::v1_7::subsets::base::io::text::snapshot::*;
                            #[path = "."]
                            pub mod date {
                                pub use semio_s_artifact_stdio_pdf_snapshot_2::standards::v1_7::subsets::base::io::text::snapshot::date::*;
                                #[cfg(test)]
                                #[path="../../../../../🚪️io/📝️text/📸️snapshot/📅️date/🧪️tests/🦀️.rs"]
                                pub mod tests;
                            }
                            #[cfg(test)]
                            #[path="../../../../../🚪️io/📝️text/📸️snapshot/🧪️tests/🏭️producer/🦀️.rs"]
                            pub mod producer_tests;
                        }
                    }
                }
            }
        }
    }
}
