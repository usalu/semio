import sys
T=sys.argv[1]+"/✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🔁️import-rebase/🦀️.rs"
s=open(T).read().rstrip("\n")
s+='''

/// 🕳️ A stroke given before its layer was deleted is never applied to anything else, however far it had come when the
/// deletion published: the document is the one the deletion alone leaves.
#[semio_framework_async_macros::async_test]
async fn a_stroke_overtaken_by_the_deletion_of_its_layer_edits_nothing_else() {
    use semio_plugin::PluginApp;
    use semio_s_artifact_raster_raster_editor::commands::{add_layer::AddLayer, delete_layer::DeleteLayer};
    let mut expected = None;
    for turns in 0.. {
        let mut identity = rebase_identity();
        let mut app = context::app().await;
        context::dispatch(&mut app, RasterCommand::AddLayer(AddLayer { kind: "pixel".into() })).await;
        let snapshot = app.snapshot().expect("the document with the new layer");
        let layer_id = semio_s_artifact_raster_raster_model::layer_node_id(snapshot.layers.last().expect("the added layer")).to_owned();
        semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(snapshot);
        rebase_edit(&mut app, &mut identity, rebase_stroke(layer_id.clone())).await;
        rebase_drive(&mut app, "local", &mut identity, turns).await;
        let stroke_was_mounted = app.has_pending_typed_operations();
        rebase_edit(&mut app, &mut identity, RasterCommand::DeleteLayer(DeleteLayer { layer_id })).await;
        rebase_drive(&mut app, "local", &mut identity, 100_000).await;
        assert!(!app.has_pending_typed_operations(), "deleted after {turns} turns: {}", app.0.typed_operation_diagnostic());
        let snapshot = app.snapshot().expect("the document after the deletion");
        let left = format!("{:?}", snapshot.layers);
        semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(snapshot);
        assert_eq!(&left, expected.get_or_insert_with(|| left.clone()), "deleted after {turns} turns");
        if !stroke_was_mounted {
            break;
        }
    }
}
'''
open(T,'w').write(s)
