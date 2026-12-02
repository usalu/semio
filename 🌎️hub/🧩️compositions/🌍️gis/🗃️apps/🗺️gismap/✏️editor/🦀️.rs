//! ✏️ The GIS map editor app of the `gis` plugin: the one instantiation of the instance runtime for [`semio_s_artifact_gis_gismap::editor::gis2d::Gis2dPlayApp`], compiled here once so the plugin crate only delegates to it.

#![allow(async_fn_in_trait)]
#![recursion_limit = "256"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::PluginApp;

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ Closed runtime app of the GIS map editor.
    pub enum GisMapEditorApp: PluginApp {
        App(VcsArtifactApp<EditorApp<semio_s_artifact_gis_gismap::editor::gis2d::Gis2dPlayApp>, <semio_s_artifact_gis_gismap::editor::gis2d::Gis2dPlayApp as semio_plugin::ArtifactEditor>::Members>),
    }
}
