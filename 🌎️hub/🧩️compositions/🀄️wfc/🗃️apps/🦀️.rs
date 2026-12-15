//! 🗃️ The closed mounted WFC application fleet.

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

use semio_hub_wfc_bitmap_editor_app::{BitmapEditorApp, BitmapEditorApps};
use semio_hub_wfc_bitmap_viewer_app::{BitmapViewerApp, BitmapViewerApps};
use semio_hub_wfc_grid2d_editor_app::{Grid2dEditorApp, Grid2dEditorApps};
use semio_hub_wfc_grid2d_viewer_app::{Grid2dViewerApp, Grid2dViewerApps};
use semio_hub_wfc_grid3d_editor_app::{Grid3dEditorApp, Grid3dEditorApps};
use semio_hub_wfc_grid3d_viewer_app::{Grid3dViewerApp, Grid3dViewerApps};
use semio_hub_wfc_wfc2d_editor_app::{Wfc2dEditorApp, Wfc2dEditorApps};
use semio_hub_wfc_wfc2d_viewer_app::{Wfc2dViewerApp, Wfc2dViewerApps};
use semio_hub_wfc_wfc3d_editor_app::{Wfc3dEditorApp, Wfc3dEditorApps};
use semio_hub_wfc_wfc3d_viewer_app::{Wfc3dViewerApp, Wfc3dViewerApps};
use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::PluginApp;

//#region 🗃️Apps
semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ Closed runtime app fleet for the five wave-function-collapse surfaces — the bitmap
    /// overlapping model, the two tiled grids (2D, 3D) and the two slot graphs (2D, 3D).
    pub enum WfcApps: PluginApp {
        BitmapEditor(BitmapEditorApps),
        BitmapViewer(BitmapViewerApps),
        Grid2dEditor(Grid2dEditorApps),
        Grid2dViewer(Grid2dViewerApps),
        Wfc2dEditor(Wfc2dEditorApps),
        Wfc2dViewer(Wfc2dViewerApps),
        Grid3dEditor(Grid3dEditorApps),
        Grid3dViewer(Grid3dViewerApps),
        Wfc3dEditor(Wfc3dEditorApps),
        Wfc3dViewer(Wfc3dViewerApps),
    }
}

impl From<BitmapEditorApp> for WfcApps {
    fn from(app: BitmapEditorApp) -> Self {
        Self::BitmapEditor(app.into())
    }
}

impl From<BitmapViewerApp> for WfcApps {
    fn from(app: BitmapViewerApp) -> Self {
        Self::BitmapViewer(app.into())
    }
}

impl From<Grid2dEditorApp> for WfcApps {
    fn from(app: Grid2dEditorApp) -> Self {
        Self::Grid2dEditor(app.into())
    }
}

impl From<Grid2dViewerApp> for WfcApps {
    fn from(app: Grid2dViewerApp) -> Self {
        Self::Grid2dViewer(app.into())
    }
}

impl From<Grid3dEditorApp> for WfcApps {
    fn from(app: Grid3dEditorApp) -> Self {
        Self::Grid3dEditor(app.into())
    }
}

impl From<Grid3dViewerApp> for WfcApps {
    fn from(app: Grid3dViewerApp) -> Self {
        Self::Grid3dViewer(app.into())
    }
}

impl From<Wfc2dEditorApp> for WfcApps {
    fn from(app: Wfc2dEditorApp) -> Self {
        Self::Wfc2dEditor(app.into())
    }
}

impl From<Wfc2dViewerApp> for WfcApps {
    fn from(app: Wfc2dViewerApp) -> Self {
        Self::Wfc2dViewer(app.into())
    }
}

impl From<Wfc3dEditorApp> for WfcApps {
    fn from(app: Wfc3dEditorApp) -> Self {
        Self::Wfc3dEditor(app.into())
    }
}

impl From<Wfc3dViewerApp> for WfcApps {
    fn from(app: Wfc3dViewerApp) -> Self {
        Self::Wfc3dViewer(app.into())
    }
}
//#endregion 🗃️Apps
