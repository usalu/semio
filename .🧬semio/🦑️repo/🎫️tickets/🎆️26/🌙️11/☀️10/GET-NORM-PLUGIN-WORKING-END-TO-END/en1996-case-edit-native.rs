//! 🧱️ Runs the current shared case-edit law with the retained EN 1996 editor.

extern crate semio_os_kernel as protocol;

use semio_s_artifact_norm_en1996_editor::En1996Family;
use semio_s_artifact_norm_en1996_model::En1996Snapshot;
use semio_s_artifact_norm_en1996_schema::checks::masonry::En1996Cases;
use semio_s_plugin_norm_app_surface::*;
use semio_s_plugin_norm_compliance::design_case::{self, CaseCatalogue, CaseRow, DesignCase, InputKind};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckReport, NormFamily, NormHost, UnitId};

#[path = "../../../../../../../✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface/🗂️design-case-surface/✏️case-edits/🧪️laws/🦀️.rs"]
mod law;

#[test]
fn case_edits_preserve_the_en1996_live_report() {
    law::assert_case_edit_paths::<En1996Family, En1996Cases>(En1996Snapshot::example(AnnexChoice::De), |document| document.cases.clone(), |document, edit| semio_s_artifact_norm_en1996_mutations_edit_rules::resolve_edit(document, edit));
}

#[test]
#[ignore = "diagnostic output for projection violations"]
fn describe_asset_scene_violations() {
    use semio_s_artifact_norm_en1996_editor::modes::edit::windows::viewport::{full_scene_of, scene_of};
    use semio_s_plugin_norm_structural_scene::Validate;
    use std::collections::HashSet;
    let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../🖼️assets");
    for entry in std::fs::read_dir(assets).expect("asset directories") {
        let entry = entry.expect("asset directory");
        let path = entry.path().join(entry.file_name()).join("🗣️.dsl.semio");
        let text = std::fs::read_to_string(&path).expect("DSL asset");
        let doc = semio_s_artifact_norm_en1996_io::text::snapshot::decode_en1996_dsl(&text).expect("DSL snapshot");
        let report = En1996Family::evaluate(&doc);
        for (source, scene) in [("live", scene_of(&doc, &report)), ("full", full_scene_of(&doc, &report))] {
            let Err(violations) = scene.validate() else { continue; };
            println!("{} {source}: {violations:?}", entry.file_name().to_string_lossy());
            let mut notes = HashSet::new();
            for (index, annotation) in scene.annotations.iter().enumerate() {
                if !notes.insert(annotation.id()) || violations.iter().any(|violation| violation.path == format!("$.annotations[{index}]")) {
                    println!("annotation {index}: {annotation:?}");
                }
            }
            let mut owners = HashSet::new();
            for owner in &scene.owners {
                if !owners.insert((format!("{:?}", owner.kind), &owner.id)) {
                    println!("duplicate owner: {owner:?}");
                }
            }
        }
    }
}
