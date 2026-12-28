//! 🎨️ Raster editor commands of the paint and filter tools: the shared paint refusals, the session filter with its lookup
//! table file and the gradient and retouch strokes.

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as schema;

use semio_s_artifact_raster_raster_editor_session::config;

#[path = "."]
pub mod commands {
    #[path = "../🚫️paint-refusal/🦀️.rs"]
    pub mod paint_refusal;
    #[path = "../🖌️set-paint-tool/🦀️.rs"]
    pub mod set_paint_tool;
    #[path = "../🌈️set-filter-kind/🦀️.rs"]
    pub mod set_filter_kind;
    #[path = "../🎚️set-filter-parameter/🦀️.rs"]
    pub mod set_filter_parameter;
    #[path = "../🌈️paint-gradient/🦀️.rs"]
    pub mod paint_gradient;
    #[path = "../🖌️retouch-stroke/🦀️.rs"]
    pub mod retouch_stroke;
    #[path = "../🔷️set-shape-kind/🦀️.rs"]
    pub mod set_shape_kind;
    #[path = "../🔤️begin-text-edit/🦀️.rs"]
    pub mod begin_text_edit;
    #[path = "../📥️import-cube/🦀️.rs"]
    pub mod import_cube;
    #[path = "../🚫️cancel-text-edit/🦀️.rs"]
    pub mod cancel_text_edit;
    #[path = "../💄️layer-style/🦀️.rs"]
    pub mod layer_style;
}
