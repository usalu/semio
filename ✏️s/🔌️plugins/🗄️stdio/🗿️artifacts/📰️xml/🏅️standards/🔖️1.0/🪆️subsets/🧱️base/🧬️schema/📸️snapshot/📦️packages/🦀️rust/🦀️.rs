//! 📸️ snapshot of `semio-s-artifact-stdio-xml` — a path-preserving carve of the artifact root mounts over the shared document model.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

pub use schema::snapshot::XmlSnapshot;
pub mod schema {
    pub use super::standards::v1_0::subsets::base::schema::*;
}
pub use crate::standards::v1_0::subsets::base::schema::mutation_support::artifact_items::{STDIO_XML_DOCUMENT_SCHEMA};

#[path = "."]
pub mod standards {
    #[path = "."]
    pub mod v1_0 {
        #[path = "."]
        pub mod subsets {
            #[path = "."]
            pub mod base {
                #[path = "."]
                pub mod schema {
                    #[path = "../../../🔨️modules/🧬️mutation-support/🦀️.rs"]
                    pub mod mutation_support;
                    #[path = "."]
                    pub mod snapshot {
                        #[path = "../../🧬️state/🦀️.rs"]
                        mod state;
                        pub use state::*;
                        pub use semio_s_artifact_stdio_xml_snapshot_document::snapshot::{
                            lexemes, markup_facts, ownership, retained, retained_equality, validate_xml_boundary_parts, validate_xml_declaration_boundary, validate_xml_document_boundaries, XmlAttr, XmlDeclaration,
                            XmlDoctype, XmlDocument, XmlDtdDeclaration, XmlExternalId, XmlNode, XmlQuote,
                        };
                        pub(crate) use semio_s_artifact_stdio_xml_snapshot_document::snapshot::position;
                        #[cfg(test)]
                        #[path = "../../🧪️tests/🔬️unit/🦀️.rs"]
                        mod tests;
                        #[cfg(test)]
                        #[path = "../../🧬️retained/🧪️tests/🔬️unit/🦀️.rs"]
                        mod retained_tests;
                        #[cfg(test)]
                        #[path = "../../🧬️retained/📥️original-rows/🧪️tests/🦀️.rs"]
                        mod original_rows_tests;
                    }
                }
                #[path = "."]
                pub mod io {
                    #[path = "."]
                    pub mod binary {
                        #[path = "../../../../🚪️io/💾️binary/📸️snapshot/🦀️.rs"]
                        pub mod snapshot;
                    }
                    #[path = "."]
                    pub mod text {
                        #[path = "../../../../🚪️io/📝️text/📸️snapshot/🦀️.rs"]
                        pub mod snapshot;
                    }
                    #[path = "."]
                    pub mod sqlite {
                        #[path = "../../../../🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs"]
                        pub mod snapshot;
                    }
                }
            }
            #[path = "."]
            pub mod valid {
                #[path = "."]
                pub mod schema {
                    #[path="../../../../../✅️valid/🧬️schema/🏅️conformance/🦀️.rs"]
                    pub mod conformance;
                }
            }
        }
    }
}
