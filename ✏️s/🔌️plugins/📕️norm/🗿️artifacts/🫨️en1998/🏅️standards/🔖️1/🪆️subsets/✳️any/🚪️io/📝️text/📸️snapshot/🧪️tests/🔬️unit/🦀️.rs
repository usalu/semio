use crate::snapshot::*;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

#[semio_framework_async_macros::async_test]
async fn default_snapshot_has_nested_site_and_building() {
    let doc = En1998Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    assert_eq!(doc.annex, semio_s_plugin_norm_compliance::AnnexChoice::De);
    assert_eq!(doc.site.importance_class, semio_s_artifact_norm_en1998_model::ImportanceClass::Ii);
    assert!(!doc.buildings.is_empty());
    assert!(!doc.buildings[0].systems.is_empty());
}
