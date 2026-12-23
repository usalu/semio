//! 🧬️ Persisted-local state of one GIS terrain VIEWER window: its camera and terrain display. Source of record: `🔣️.json`.

use crate::schema::terrain_descriptor::display::TerrainDisplaySettings;

/// 🎚️ Per window, so two read-only panes look independently without ever writing the artifact lane.
#[derive(semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, Clone, Debug, Default, PartialEq, semio_os_kernel::DslArtifact, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[artifact(id = "gis.gisterrainviewerwindowcfg")]
#[dsl(layout = "lines")]
pub struct GisTerrainViewerWindowConfig {
    /// 🎥️ The free world camera JSON. An empty value frames the terrain automatically.
    pub camera_json: String,
    #[dsl(block)]
    pub display: TerrainDisplaySettings,
}

/// 🔺️ Sparse delta: only the fields a mutation changes.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
pub struct GisTerrainViewerWindowConfigDiff {
    #[value(skip_serializing_if = "Option::is_none")]
    pub camera_json: Option<String>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub display: Option<TerrainDisplaySettings>,
}

impl protocol::MutationDiff<GisTerrainViewerWindowConfig> for GisTerrainViewerWindowConfigDiff {}

impl protocol::ColdMutationDiff<GisTerrainViewerWindowConfig> for GisTerrainViewerWindowConfigDiff {
    fn absorb(&mut self, other: Self) {
        self.camera_json = other.camera_json.or_else(|| self.camera_json.take());
        self.display = other.display.or_else(|| self.display.take());
    }

    fn apply(&self, unpublished: &mut GisTerrainViewerWindowConfig, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let display = self.display.clone().map(TerrainDisplaySettings::validate).transpose()
            .map_err(|error| protocol::MutationApplyError::new("mutation.invalid", error.to_string()).at(["display"]))?;
        if let Some(camera_json) = &self.camera_json {
            unpublished.camera_json.clone_from(camera_json);
        }
        if let Some(display) = display {
            unpublished.display = display;
        }
        Ok(())
    }
}

impl protocol::DiffAlgebra<GisTerrainViewerWindowConfig> for GisTerrainViewerWindowConfigDiff {
    fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

impl protocol::ColdDiffAlgebra<GisTerrainViewerWindowConfig> for GisTerrainViewerWindowConfigDiff {
    fn inverse(&self, base: &GisTerrainViewerWindowConfig) -> Self {
        Self {
            camera_json: self.camera_json.as_ref().map(|_| base.camera_json.clone()),
            display: self.display.as_ref().map(|_| base.display.clone()),
        }
    }
}
