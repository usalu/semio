//! 🗃️ The closed mounted Nest application fleet.

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

use semio_hub_nest_nest2d_editor_app::{Nest2dEditorApp, Nest2dEditorApps};
use semio_hub_nest_nest3d_editor_app::{Nest3dEditorApp, Nest3dEditorApps};
use semio_hub_nest_nest2d_viewer_app::{Nest2dViewerApp, Nest2dViewerApps};
use semio_hub_nest_nest3d_viewer_app::{Nest3dViewerApp, Nest3dViewerApps};
use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::PluginApp;

//#region 🗃️Apps
semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ Closed runtime app fleet for the nesting surfaces.
    pub enum NestApps: PluginApp {
        Nest2dEditor(Nest2dEditorApps),
        Nest2dViewer(Nest2dViewerApps),
        Nest3dEditor(Nest3dEditorApps),
        Nest3dViewer(Nest3dViewerApps),
    }
}

impl From<Nest2dEditorApp> for NestApps {
    fn from(app: Nest2dEditorApp) -> Self {
        Self::Nest2dEditor(app.into())
    }
}

impl From<Nest2dViewerApp> for NestApps {
    fn from(app: Nest2dViewerApp) -> Self {
        Self::Nest2dViewer(app.into())
    }
}
impl From<Nest3dEditorApp> for NestApps {
    fn from(app: Nest3dEditorApp) -> Self {
        Self::Nest3dEditor(app.into())
    }
}

impl From<Nest3dViewerApp> for NestApps {
    fn from(app: Nest3dViewerApp) -> Self {
        Self::Nest3dViewer(app.into())
    }
}
//#endregion 🗃️Apps
