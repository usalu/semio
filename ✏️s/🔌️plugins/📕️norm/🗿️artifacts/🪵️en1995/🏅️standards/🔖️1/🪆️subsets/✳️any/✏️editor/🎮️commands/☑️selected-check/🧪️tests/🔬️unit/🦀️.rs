use crate::commands::selected_check::*;
use semio_plugin::HistoryView;
use semio_s_plugin_norm_results_config::ChangeSelectedCheckId;
use semio_plugin::NoConfig;
use semio_s_artifact_norm_en1995_model::En1995Snapshot;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;

#[semio_framework_async_macros::async_test]
async fn handle_emits_only_a_config_operation() {
    let projection = En1995Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let config = NoConfig::default();
    let emit = handle(&SetSelectedCheckId { id: Some("c4".into()) }, &ArtifactView::new(&projection, &HistoryView::empty()), &ConfigView { snapshot: &config, window: None }).expect("handle");
    assert!(emit.artifact_mutations.is_empty(), "a view action must never emit document operations");
    assert!(emit.config_mutations.is_empty());
    assert!(emit.window_config_mutations.is_empty());
    assert_eq!(window_mutation(&SetSelectedCheckId { id: Some("c4".into()) }), ChangeSelectedCheckId { id: Some("c4".into()) }.into());
}
