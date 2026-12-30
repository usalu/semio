//! 🧬️ Persisted-local configuration schema of one Block board window.

/// 🎥️ A canvas camera, the framing revision of the drawing it was set on, and whether it came from zoom to fit. Zoom 0 is no view.
#[derive(semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive, Clone, Copy, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
pub struct BlockBoardView {
    pub x: f64,
    pub y: f64,
    pub zoom: f64,
    pub revision: u32,
    pub fitted: bool,
}

impl BlockBoardView {
    /// 🩺️ Whether this is a camera a canvas can stand at: finite, with a positive zoom.
    pub fn usable(&self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.zoom.is_finite() && self.zoom > 0.0
    }
}

/// 🎚️ What one board window keeps.
#[derive(semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, Clone, Debug, Default, PartialEq, semio_os_kernel::DslArtifact, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase", default)]
#[dsl(layout = "lines")]
#[artifact(id = "s.block.block.boardwindow.config", extension = "blockboardwindowcfg")]
pub struct BlockBoardWindowConfig {
    #[dsl(block)]
    pub view: BlockBoardView,
}
