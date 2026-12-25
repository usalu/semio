//! 🧵️ gbxml-xml of `semio-s-artifact-bim-model` — a path-preserving carve of the gbXML writer: the retained element tree, its paged text and its unique names.

#[path = "."]
pub mod standards {
    #[path = "."]
    pub mod v1 {
        #[path = "."]
        pub mod subsets {
            #[path = "."]
            pub mod any {
                #[path = "."]
                pub mod io {
                    #[path = "."]
                    pub mod export {
                        #[path = "."]
                        pub mod gbxml {
                            #[path = "../../🦀️.rs"]
                            mod xml;
                            pub use xml::{GbxmlAttribute, GbxmlContent, GbxmlElement, GbxmlText, GbxmlTextCursor, GbxmlTextPart, GbxmlTreeSource};

                            #[path = "../../🌐️view/🦀️.rs"]
                            pub mod markup;

                            #[path = "../../../📤️pages/🦀️.rs"]
                            mod pages;
                            pub use pages::GbxmlPages;

                            #[path = "../../../🎟️names/🦀️.rs"]
                            mod original_names;
                            pub use original_names::{GbxmlNameSource, OriginalNames};
                        }
                    }
                }
            }
        }
    }
}
