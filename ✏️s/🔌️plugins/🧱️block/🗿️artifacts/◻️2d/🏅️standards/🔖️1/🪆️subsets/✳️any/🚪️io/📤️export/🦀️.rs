//! 📤️ block-2d-io write.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "🕸️picture/🦀️.rs"]
pub mod picture;
#[path = "../🔣️json/🦀️.rs"]
pub mod json_native;
#[path = "🧵️serializers/🗿️artifacts/🧩️puzzle/🦀️.rs"]
pub mod puzzle_catalog;
#[path = "."]
pub mod serializers {
    #[path = "."]
    pub mod artifacts {
        #[path = "."]
        pub mod svg {
            #[path = "."]
            pub mod v1_1 {
                #[path = "🧵️serializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🦀️.rs"]
                pub mod any;
            }
        }
        #[path = "."]
        pub mod dxf {
            #[path = "."]
            pub mod v_r12 {
                #[path = "🧵️serializers/🗿️artifacts/📐️dxf/🔖️r12/✳️any/🦀️.rs"]
                pub mod any;
            }
        }
        #[path = "."]
        pub mod dwg {
            #[path = "."]
            pub mod v_ac1024 {
                #[path = "🧵️serializers/🗿️artifacts/🖊️dwg/🔖️ac1024/✳️any/🦀️.rs"]
                pub mod any;
            }
        }
        #[path = "."]
        pub mod pdf {
            #[path = "."]
            pub mod v1_4 {
                #[path = "🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.4/✳️any/🦀️.rs"]
                pub mod any;
            }
        }
        #[path = "."]
        pub mod png {
            #[path = "."]
            pub mod v1_2 {
                #[path = "🧵️serializers/🗿️artifacts/📷️png/🔖️1.2/✳️any/🦀️.rs"]
                pub mod any;
            }
        }
        #[path = "."]
        pub mod json {
            #[path = "."]
            pub mod v_rfc8259 {
                #[path = "🧵️serializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs"]
                pub mod any;
            }
        }
        #[path = "."]
        pub mod txt {
            #[path = "."]
            pub mod v_utf_8 {
                #[path = "🧵️serializers/🗿️artifacts/🔤️txt/🔖️utf-8/✳️any/🦀️.rs"]
                pub mod any;
            }
        }
        #[path = "."]
        pub mod zip {
            #[path = "."]
            pub mod v2_0 {
                #[path = "🧵️serializers/🗿️artifacts/🎒️zip/🔖️2.0/✳️any/🦀️.rs"]
                pub mod any;
            }
        }
    }
}
#[path = "🧵️serializers/🗿️artifacts/🧿️semio/🔖️v1/🦀️.rs"]
pub mod semio_hubs;
//#endregion 🪢️Mounts
