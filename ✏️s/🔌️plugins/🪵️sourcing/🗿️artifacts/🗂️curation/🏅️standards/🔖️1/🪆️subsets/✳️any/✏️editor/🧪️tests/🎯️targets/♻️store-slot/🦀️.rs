//! ♻️ The Store slot release laws of the sourcing curation editor: an app mounted after a closed or dropped app on the same thread works, because slots belong to their instance and close releases them.
extern crate semio_os_kernel as protocol;
pub use semio_s_artifact_sourcing_curation::*;
pub mod editor_unit_tests {
    pub(crate) mod context {
        pub use semio_s_artifact_sourcing_curation_harness_mount::*;
    }
}
use crate::editor_unit_tests::context::new_app;
use semio_plugin::PluginApp;

//#region ♻️StoreSlotRelease
/// ♻️ A second app mounted on the same thread after the first one was explicitly closed and dropped works: closing releases its Store slots and the fixture scope pays its own retirement.
#[semio_framework_async_macros::async_test]
async fn a_closed_app_leaves_the_thread_ready_for_the_next_app() {
    for _ in 0..2 {
        let mut app = new_app().await;
        app.close_fixture();
        assert!(app.close_terminal_is_empty());
        drop(app);
    }
}

/// ♻️ An app dropped without an explicit close closes itself on drop, so the next app on the thread still mounts.
#[semio_framework_async_macros::async_test]
async fn a_dropped_app_closes_itself_so_the_next_app_mounts() {
    drop(new_app().await);
    let app = new_app().await;
    assert!(!app.close_terminal_is_empty());
}

/// ♻️ Closing a closed app is a no-op, also on the implicit close at drop.
#[semio_framework_async_macros::async_test]
async fn closing_twice_is_a_no_op() {
    let mut app = new_app().await;
    app.close_fixture();
    app.close_fixture();
    assert!(app.close_terminal_is_empty());
}
//#endregion ♻️StoreSlotRelease
