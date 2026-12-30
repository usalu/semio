//! 🧩️ Editor unit tests of every window, panel and command, run against the public editor surface.

pub use semio_s_artifact_norm_din4108_editor::*;

#[path = "../../🪟️windows/🧰️standard/🧪️tests/🔬️unit/🦀️.rs"]
mod tests_standard;

#[path = "../../🪟️windows/📈️diagrams/🧪️tests/🔬️unit/🦀️.rs"]
mod tests_4;

#[path = "../../🪟️windows/🧊️viewport/🧪️tests/🔬️unit/🦀️.rs"]
mod tests_5;

#[path = "../../🎮️commands/☑️selected-check/🧪️tests/🔬️unit/🦀️.rs"]
mod tests_7;

#[path = "../../📌️panels/📚️catalogue/🧪️tests/🔬️unit/🦀️.rs"]
mod tests_8;

#[path = "../../📌️panels/🔍️inspection/🧪️tests/🔬️unit/🦀️.rs"]
mod tests_9;

#[path = "../../📌️panels/🗿️artifact/🧪️tests/🔬️unit/🦀️.rs"]
mod tests_10;

#[path = "../🔬️unit/🦀️.rs"]
pub(crate) mod unit_tests;

/// 🏗️ The scaled document of the latency bench, checked for content in every build: it reaches the size of the bench, the live scene holds the same entities as the one projected from scratch, and a handle with a free range commits an edit.
#[test]
fn the_scaled_bench_document_projects_alike_live_and_in_full_and_commits_a_drag() {
    use semio_s_artifact_norm_din4108_editor::windows::viewport;
    use semio_s_artifact_norm_din4108_model::Din4108Snapshot;
    use semio_s_plugin_norm_app_surface::direct_manipulation::writes_for;
    use semio_s_plugin_norm_app_surface::{instance_request, latency_bench, live_set_fields, viewport3d::picking::granularity, NormLiveEditor};
    let document = latency_bench::scaled::<Din4108PlayApp>(&Din4108Snapshot::default());
    let report = <Din4108Family as semio_s_plugin_norm_compliance::NormFamily>::live_report(&document, &semio_s_plugin_norm_compliance::LiveRequest::of_thread(semio_s_plugin_norm_compliance::incremental_evaluation::CancelToken::never()));
    let ids = |scene: &semio_s_plugin_norm_structural_scene::StructuralScene| scene.entities.iter().map(|entity| (granularity(entity.entity.kind), entity.entity.id.clone())).collect::<std::collections::BTreeSet<_>>();
    let scene = viewport::scene_of(&document, &report);
    assert_eq!(ids(&scene), ids(&viewport::full_scene_of(&document, &report)));
    let entities = <Din4108PlayApp as NormLiveEditor>::live_entities(&document, &instance_request());
    assert!(entities.len() >= latency_bench::MIN_ENTITIES, "{} entities", entities.len());
    let (entity, handle, lo, hi) = entities
        .iter()
        .find_map(|entity| {
            <Din4108PlayApp as NormLiveEditor>::live_handles(&document, std::slice::from_ref(entity), &instance_request()).into_iter().find_map(|handle| {
                let (lo, hi) = handle.limits.as_ref().map_or((0.0, 1.0), |limits| (limits.clamp(-1.0e9), limits.clamp(1.0e9)));
                (writes_for(&handle, lo) != writes_for(&handle, hi)).then_some((entity, handle, lo, hi))
            })
        })
        .expect("a handle with a free range");
    let commits = |s: f64, origin: f64| {
        let gesture = format!(r#"{{"entity":{{"kind":"{}","id":"{}"}},"handle":"{}","s":{s},"origin":{origin},"phase":"commit"}}"#, granularity(entity.kind), entity.id, handle.id);
        !live_set_fields::<Din4108PlayApp>(&document, "[]", Some(&gesture), None, &instance_request()).expect("the drag commits").artifact_mutations.is_empty()
    };
    assert!(commits(hi, lo) || commits(lo, hi), "a drag of {} edits the document", handle.id);
}
