//! 🗿️ The foreign hops of `s.vcs.vcs`: one mounted leaf per stdio artifact and direction.

#[path = "."]
pub mod import {
    #[path = "."]
    pub mod deserializers {
        #[path = "."]
        pub mod artifacts {
            #[path = "."]
            pub mod semio {
                #[path = "."]
                pub mod v1 {
                    #[path = "../📥️import/🧩️deserializers/🗿️artifacts/🧿️semio/🔖️v1/📊️table/🦀️.rs"]
                    pub mod table;
                    #[path = "../📥️import/🧩️deserializers/🗿️artifacts/🧿️semio/🔖️v1/🕸️graph/🦀️.rs"]
                    pub mod graph;
                }
            }
            #[path = "."]
            pub mod csv {
                #[path = "."]
                pub mod v_rfc4180 {
                    #[path = "../📥️import/🧩️deserializers/🗿️artifacts/📊️csv/🔖️rfc4180/✳️any/🦀️.rs"]
                    pub mod any;
                }
            }
            #[path = "."]
            pub mod tsv {
                #[path = "."]
                pub mod v_iana {
                    #[path = "../📥️import/🧩️deserializers/🗿️artifacts/📑️tsv/🔖️iana/✳️any/🦀️.rs"]
                    pub mod any;
                }
            }
            #[path = "."]
            pub mod xlsx {
                #[path = "."]
                pub mod v_ecma_376 {
                    #[path = "../📥️import/🧩️deserializers/🗿️artifacts/📕️xlsx/🔖️ecma-376/✳️any/🦀️.rs"]
                    pub mod any;
                }
            }
            #[path = "."]
            pub mod json {
                #[path = "."]
                pub mod v_rfc8259 {
                    #[path = "../📥️import/🧩️deserializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs"]
                    pub mod any;
                }
            }
            #[path = "."]
            pub mod txt {
                #[path = "."]
                pub mod v_utf_8 {
                    #[path = "../📥️import/🧩️deserializers/🗿️artifacts/🔤️txt/🔖️utf-8/✳️any/🦀️.rs"]
                    pub mod any;
                }
            }
            #[path = "."]
            pub mod zip {
                #[path = "."]
                pub mod v2_0 {
                    #[path = "../📥️import/🧩️deserializers/🗿️artifacts/🎒️zip/🔖️2.0/✳️any/🦀️.rs"]
                    pub mod any;
                }
            }
        }
    }
}
#[path = "."]
pub mod export {
    #[path = "."]
    pub mod serializers {
        #[path = "."]
        pub mod artifacts {
            #[path = "."]
            pub mod semio {
                #[path = "."]
                pub mod v1 {
                    #[path = "../📤️export/🧵️serializers/🗿️artifacts/🧿️semio/🔖️v1/📊️table/🦀️.rs"]
                    pub mod table;
                    #[path = "../📤️export/🧵️serializers/🗿️artifacts/🧿️semio/🔖️v1/🕸️graph/🦀️.rs"]
                    pub mod graph;
                }
            }
            #[path = "."]
            pub mod csv {
                #[path = "."]
                pub mod v_rfc4180 {
                    #[path = "../📤️export/🧵️serializers/🗿️artifacts/📊️csv/🔖️rfc4180/✳️any/🦀️.rs"]
                    pub mod any;
                }
            }
            #[path = "."]
            pub mod tsv {
                #[path = "."]
                pub mod v_iana {
                    #[path = "../📤️export/🧵️serializers/🗿️artifacts/📑️tsv/🔖️iana/✳️any/🦀️.rs"]
                    pub mod any;
                }
            }
            #[path = "."]
            pub mod xlsx {
                #[path = "."]
                pub mod v_ecma_376 {
                    #[path = "../📤️export/🧵️serializers/🗿️artifacts/📕️xlsx/🔖️ecma-376/✳️any/🦀️.rs"]
                    pub mod any;
                }
            }
            #[path = "."]
            pub mod json {
                #[path = "."]
                pub mod v_rfc8259 {
                    #[path = "../📤️export/🧵️serializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs"]
                    pub mod any;
                }
            }
            #[path = "."]
            pub mod txt {
                #[path = "."]
                pub mod v_utf_8 {
                    #[path = "../📤️export/🧵️serializers/🗿️artifacts/🔤️txt/🔖️utf-8/✳️any/🦀️.rs"]
                    pub mod any;
                }
            }
            #[path = "."]
            pub mod zip {
                #[path = "."]
                pub mod v2_0 {
                    #[path = "../📤️export/🧵️serializers/🗿️artifacts/🎒️zip/🔖️2.0/✳️any/🦀️.rs"]
                    pub mod any;
                }
            }
        }
    }
}
