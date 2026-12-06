//! 🎬️ EN 1990 structural scene — the Rust SUBJECT adapter: the committed document is projected by the production `project`, and the named entity's kind, drag handles and focused diagrams are read off the production scene, handle and diagram functions. Step plumbing is the shared norm step layer.

use semio_repo_test_host::Adapter;

#[allow(dead_code)]
#[path = "../../../../../../../../../🔮️oracles/🥒️steps/🦀️.rs"]
mod steps;

#[cfg(feature = "sut")]
mod subject {
    use super::steps::Binding;
    use semio_s_artifact_norm_en1990_inferences::evaluate;
    use semio_s_artifact_norm_en1990_io::text::snapshot::decode_en1990_snapshot_json;
    use semio_s_artifact_norm_en1990_scene::{handles, project, SceneInput};
    use semio_s_artifact_norm_en1990_scene_diagrams::diagrams;
    use semio_s_plugin_norm_structural_scene::SceneRevision;

    pub fn binding() -> Binding {
        let mut bound = Binding::none();
        bound.scene = Box::new(|context, fixture, entity| {
            let text = String::from_utf8(context.input_bytes(fixture)?).map_err(|error| format!("{fixture}: {error}"))?;
            let document = decode_en1990_snapshot_json(&text).map_err(|error| format!("{fixture}: {error}"))?;
            let report = evaluate(&document);
            let input = SceneInput { document: &document, report: &report, placements: &[], revision: SceneRevision { document_seq: 0, report_seq: 0 }, combination: None, traffic_group: None };
            let scene = project(&input);
            let drawn = scene.entities.iter().find(|candidate| candidate.entity.id == entity).ok_or_else(|| format!("the scene draws no entity {entity}; it draws {:?}", scene.entities.iter().map(|candidate| candidate.entity.id.to_string()).collect::<Vec<_>>()))?;
            let kind = format!("{:?}", drawn.entity.kind).to_lowercase();
            Ok((kind, handles(&document, &[], std::slice::from_ref(&drawn.entity)).len(), diagrams(&document, &report, Some(entity), None).len()))
        });
        bound
    }
}

/// 🧭️ Registration is by scenario family; this scene case has no reference implementation, so only the subject role exists.
pub fn adapter() -> Adapter {
    #[allow(unused_mut)]
    let mut built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    {
        built = steps::norm_adapter(subject::binding());
    }
    built
}
