//! 🧬️ GIS map viewer window-config schema — the free map camera one concrete `gis2d-view-map` window
//! retains. Source of record: `🔣️.json`.

/// 🧭️ The retained map camera. A pan carries the three keys the react `TiledMapHost` sends under `camera`
/// (`MapCamera {x, y, zoom}`). A `framed` camera is one only the window can resolve: `zoom` is the closest it may use and it
/// shows the span around `x`, `y`; with `focus` a closer window that shows the span is only centred.
#[derive(Clone, Copy, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[value(default)]
#[cfg_attr(test, serde(rename_all = "camelCase", default))]
pub struct GisMapViewerCamera {
    pub x: f64,
    pub y: f64,
    pub zoom: f64,
    #[value(skip_serializing_if = "is_zero")]
    #[cfg_attr(test, serde(skip_serializing_if = "is_zero"))]
    pub span_x: f64,
    #[value(skip_serializing_if = "is_zero")]
    #[cfg_attr(test, serde(skip_serializing_if = "is_zero"))]
    pub span_y: f64,
    #[value(skip_serializing_if = "is_false")]
    #[cfg_attr(test, serde(skip_serializing_if = "is_false"))]
    pub framed: bool,
    #[value(skip_serializing_if = "is_false")]
    #[cfg_attr(test, serde(skip_serializing_if = "is_false"))]
    pub focus: bool,
}

fn is_zero(value: &f64) -> bool {
    *value == 0.0
}

fn is_false(value: &bool) -> bool {
    !*value
}

impl Default for GisMapViewerCamera {
    /// 🌍️ The host's own default map camera. A fresh window never shows it: `render` publishes only a
    /// STORED camera, and an unstored window keeps the default scene camera the host fits to the world.
    fn default() -> Self {
        Self { x: 0.0, y: 0.0, zoom: 1.0, span_x: 0.0, span_y: 0.0, framed: false, focus: false }
    }
}

impl GisMapViewerCamera {
    /// ✅️ A camera is admissible when every coordinate is finite, the zoom is positive and no span is negative.
    pub fn is_valid(&self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.zoom.is_finite() && self.zoom > 0.0 && [self.span_x, self.span_y].iter().all(|span| span.is_finite() && *span >= 0.0)
    }


}

/// 🎚️ Persisted local state for ONE concrete `gis2d-view-map` viewer window: its camera, hidden layers, render mode, vector style and
/// level of detail. Per WINDOW — two open map panes look independently, and a read-only surface may not write the artifact lane at all.
#[derive(semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, Clone, Debug, PartialEq, semio_os_kernel::DslArtifact, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase", default)]
#[cfg_attr(test, serde(rename_all = "camelCase", default))]
#[dsl(layout = "lines")]
#[artifact(id = "gis.mapviewerwindowcfg")]
pub struct GisMapViewerWindowConfig {
    #[dsl(block)]
    pub camera: GisMapViewerCamera,
    pub hidden_layers: Vec<String>,
    pub render_mode: String,
    pub vector_style: String,
    pub lod_mode: String,
    pub layer_order: Vec<String>,
}

impl Default for GisMapViewerWindowConfig {
    /// 🌍️ Every layer visible, raster and vector tiles combined, colored, automatic level of detail.
    fn default() -> Self {
        Self { camera: GisMapViewerCamera::default(), hidden_layers: Vec::new(), render_mode: "combined".into(), vector_style: "colored".into(), lod_mode: "automatic".into(), layer_order: Vec::new() }
    }
}

/// 🔺️ Sparse delta of the viewer window's retained state: only the fields a mutation changes.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase", default)]
#[cfg_attr(test, serde(rename_all = "camelCase", default))]
pub struct GisMapViewerWindowConfigDiff {
    #[value(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, serde(skip_serializing_if = "Option::is_none"))]
    pub camera: Option<GisMapViewerCamera>,
    #[value(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, serde(skip_serializing_if = "Option::is_none"))]
    pub hidden_layers: Option<Vec<String>>,
    #[value(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, serde(skip_serializing_if = "Option::is_none"))]
    pub render_mode: Option<String>,
    #[value(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, serde(skip_serializing_if = "Option::is_none"))]
    pub vector_style: Option<String>,
    #[value(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, serde(skip_serializing_if = "Option::is_none"))]
    pub lod_mode: Option<String>,
    #[value(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, serde(skip_serializing_if = "Option::is_none"))]
    pub layer_order: Option<Vec<String>>,
}

impl protocol::MutationDiff<GisMapViewerWindowConfig> for GisMapViewerWindowConfigDiff {}

impl protocol::ColdMutationDiff<GisMapViewerWindowConfig> for GisMapViewerWindowConfigDiff {
    fn absorb(&mut self, other: Self) {
        self.camera = other.camera.or(self.camera);
        self.hidden_layers = other.hidden_layers.or_else(|| self.hidden_layers.take());
        self.render_mode = other.render_mode.or_else(|| self.render_mode.take());
        self.vector_style = other.vector_style.or_else(|| self.vector_style.take());
        self.lod_mode = other.lod_mode.or_else(|| self.lod_mode.take());
        self.layer_order = other.layer_order.or_else(|| self.layer_order.take());
    }

    fn apply(&self, unpublished: &mut GisMapViewerWindowConfig, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let base = &*unpublished;
        *unpublished = GisMapViewerWindowConfig {
            camera: self.camera.unwrap_or(base.camera),
            hidden_layers: self.hidden_layers.clone().unwrap_or_else(|| base.hidden_layers.clone()),
            render_mode: self.render_mode.clone().unwrap_or_else(|| base.render_mode.clone()),
            vector_style: self.vector_style.clone().unwrap_or_else(|| base.vector_style.clone()),
            lod_mode: self.lod_mode.clone().unwrap_or_else(|| base.lod_mode.clone()),
            layer_order: self.layer_order.clone().unwrap_or_else(|| base.layer_order.clone()),
        };
        Ok(())
    }
}

impl protocol::DiffAlgebra<GisMapViewerWindowConfig> for GisMapViewerWindowConfigDiff {
    fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

impl protocol::ColdDiffAlgebra<GisMapViewerWindowConfig> for GisMapViewerWindowConfigDiff {
    fn inverse(&self, base: &GisMapViewerWindowConfig) -> Self {
        Self {
            camera: self.camera.map(|_| base.camera),
            hidden_layers: self.hidden_layers.as_ref().map(|_| base.hidden_layers.clone()),
            render_mode: self.render_mode.as_ref().map(|_| base.render_mode.clone()),
            vector_style: self.vector_style.as_ref().map(|_| base.vector_style.clone()),
            lod_mode: self.lod_mode.as_ref().map(|_| base.lod_mode.clone()),
            layer_order: self.layer_order.as_ref().map(|_| base.layer_order.clone()),
        }
    }
}
