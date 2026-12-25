//! 🔬️ Law: the copy extent of a view is exactly what its native copy allocates.
use super::*;

#[test]
fn copy_extent_is_the_allocation_of_a_native_copy() {
    for rows in [0usize, 1, 300] {
        let mut view = ViewModel::new(Locale::De, Terminology::Native);
        view.panel_json = Some("α🙂".repeat(rows));
        view.session_identity = Some(ViewSessionIdentity { user_id: "user".into(), display_name: "Ueli".into() });
        view.tree_windows = (0..rows).map(|row| TreeWindowRequest { body_key: "library".into(), node_key: format!("folder-{row}"), open: None, offset: 0, rows: 24 }).collect();
        view.window_instances = vec![ViewWindowInstance { id: "plan".into(), window_kind_id: "bim-plan".into() }; rows];
        let (copy, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| view.clone());
        assert_eq!(heap.requested_bytes, view.copy_extent().1, "{rows} rows");
        assert_eq!(copy, view);
    }
}
