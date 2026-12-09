//! 🏛️ Mounted app dispatch published from artifact-owned Stdio contributions.

#![recursion_limit = "256"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🎛️ Mounted app dispatch for this artifact dialect.
    pub enum StdioGifApps: PluginApp {
        Gif87aEditor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_gif::editor::gif_87a::Gif87aEditor>>),
        Gif87aViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_gif::viewer::gif_87a::Gif87aViewer>>),
        Gif89aEditor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_gif::editor::gif_89a::Gif89aEditor>>),
        Gif89aViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_gif::viewer::gif_89a::Gif89aViewer>>),
    }
}
