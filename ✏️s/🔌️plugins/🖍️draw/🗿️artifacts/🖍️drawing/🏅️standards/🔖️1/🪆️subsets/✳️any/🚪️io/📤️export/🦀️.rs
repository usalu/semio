//! 📤️ Drawing export: the serializers that write a drawing as SVG, PDF, PNG, JSON, TXT, DWG, DXF and the semio drawing hub, and the owned export job.

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;

use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
pub use serializers::artifacts::semio::v1::drawing::{semio_drawing_layers,semio_drawing_node_from_plan_node,semio_drawing_place,semio_drawing_snapshot};

use semio_s_artifact_draw_drawing_write_support as writer_work;
use semio_s_artifact_draw_drawing_write_support::scope_geometry;

//#region 🪢️TaxonomyMounts
#[path = "📦️owned/🦀️.rs"]
pub mod owned;
#[path = "."]
pub mod serializers {
    #[path = "."]
    pub mod artifacts {
        #[path = "."]
        pub mod semio {
            #[path = "."]
            pub mod v1 {
                #[path = "🧵️serializers/🗿️artifacts/🧿️semio/🔖️v1/🖊️drawing/🦀️.rs"]
                pub mod drawing;
            }
        }
        #[path = "."]
        pub mod dwg {
            #[path = "."]
            pub mod v_ac1018 {
                #[path = "🧵️serializers/🗿️artifacts/🖊️dwg/🔖️ac1018/✳️any/🦀️.rs"]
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
        pub mod json {
            #[path = "."]
            pub mod v_rfc8259 {
                #[path = "🧵️serializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs"]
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
        pub mod svg {
            #[path = "."]
            pub mod v1_1 {
                #[path = "🧵️serializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🦀️.rs"]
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
    }
}
//#endregion 🪢️TaxonomyMounts
