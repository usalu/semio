//! 📥️ block-2d-io read.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "🕸️picture/🦀️.rs"]
pub mod picture;
#[path = "."]
pub mod deserializers {
    #[path = "."]
    pub mod artifacts {
        #[path = "."]
        pub mod svg {
            #[path = "."]
            pub mod v1_1 {
                #[path = "🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🦀️.rs"]
                pub mod any;
            }
        }
        #[path = "."]
        pub mod dxf {
            #[path = "."]
            pub mod v_r12 {
                #[path = "🧩️deserializers/🗿️artifacts/📐️dxf/🔖️r12/✳️any/🦀️.rs"]
                pub mod any;
            }
        }
        #[path = "."]
        pub mod dwg {
            #[path = "."]
            pub mod v_ac1024 {
                #[path = "🧩️deserializers/🗿️artifacts/🖊️dwg/🔖️ac1024/✳️any/🦀️.rs"]
                pub mod any;
            }
        }
        #[path = "."]
        pub mod pdf {
            #[path = "."]
            pub mod v1_4 {
                #[path = "🧩️deserializers/🗿️artifacts/📖️pdf/🔖️1.4/✳️any/🦀️.rs"]
                pub mod any;
            }
        }
        #[path = "."]
        pub mod json {
            #[path = "."]
            pub mod v_rfc8259 {
                #[path = "🧩️deserializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs"]
                pub mod any;
            }
        }
        #[path = "."]
        pub mod txt {
            #[path = "."]
            pub mod v_utf_8 {
                #[path = "🧩️deserializers/🗿️artifacts/🔤️txt/🔖️utf-8/✳️any/🦀️.rs"]
                pub mod any;
            }
        }
        #[path = "."]
        pub mod zip {
            #[path = "."]
            pub mod v2_0 {
                #[path = "🧩️deserializers/🗿️artifacts/🎒️zip/🔖️2.0/✳️any/🦀️.rs"]
                pub mod any;
            }
        }
    }
}
#[path = "🧩️deserializers/🗿️artifacts/🧿️semio/🔖️v1/🦀️.rs"]
pub mod semio_hubs;
//#endregion 🪢️Mounts
