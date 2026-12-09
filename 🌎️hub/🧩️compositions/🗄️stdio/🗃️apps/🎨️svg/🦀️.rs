//! 🏛️ Mounted app dispatch published from artifact-owned Stdio contributions.

#![recursion_limit = "256"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🎛️ Mounted app dispatch for this artifact dialect.
    pub enum StdioSvgApps: PluginApp {
        SvgAnyEditor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_svg::editor::svg_any::SvgAnyEditor>>),
        SvgAnyViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_svg::viewer::svg_any::SvgAnyViewer>>),
        SvgBasicEditor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_svg::editor::svg_basic::SvgBasicEditor>>),
        SvgBasicViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_svg::viewer::svg_basic::SvgBasicViewer>>),
        SvgTinyEditor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_svg::editor::svg_tiny::SvgTinyEditor>>),
        SvgTinyViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_svg::viewer::svg_tiny::SvgTinyViewer>>),
    }
}
