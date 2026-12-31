//! 🎬️ `setActiveExample` — loads one of this subset's committed example documents as the open document. The example TEXT is
//! the source of truth; the load is the artifact's reset-document effect (frames travel as load content), never mutation
//! rows: an example switch is not an edit and leaves no history row.

use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::decode_still_image;
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::examples::example_text;
use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::durable_remodeling_asset;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::store_remodeling_asset;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::ImageAsset;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️Payload
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "set-active-example")]
pub struct SetActiveExample {
    pub example_id: String,
}
//#endregion 🔖️Payload

//#region 🔖️Handler
/// 🎬️ Loads the named example as the open document; the canonical empty id `""` loads the empty document. An unknown id, or an example whose committed text no longer parses, is a
/// no-op rather than a fault: the picker is a navigation affordance. A document that already equals the example (the boot
/// document IS the boot example) answers an empty emit, so the shell's boot-time `setActiveExample` loads nothing.
pub fn handle(payload: &SetActiveExample, doc: &ArtifactView<'_, RemodelingSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<RemodelingMutation, NoConfigMutation>, Fault> {
    let mut next = match payload.example_id.as_str() {
        "" => RemodelingSnapshot::default(),
        id => {
            let Some(text) = example_text(id) else { return Ok(Emit::default()) };
            let Ok(next) = semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::io::text::snapshot::parse_dsl(text) else { return Ok(Emit::default()) };
            next
        }
    };
    example_media_content(&payload.example_id, &mut next);
    use semio_s_artifact_remodel_remodeling_examples::examples::components;
    if payload.example_id == "authored-two-dwellings" || components::solids(&payload.example_id).is_some() {
        use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingComponentInstance;
        let source = components::instances(&payload.example_id).ok_or_else(|| Fault::from("remodeling.example.invalid-assembly"))?;
        let mut geometry = std::collections::BTreeMap::new();
        for item in &source {
            if geometry.contains_key(&item.component) { continue; }
            let solids = components::solids(&item.component).ok_or_else(|| Fault::from("remodeling.example.invalid-component"))?;
            geometry.insert(item.component.clone(), authored_component_mesh(solids));
        }
        let definitions: Vec<_> = geometry.into_iter().map(|(id, mesh)| (id.clone(), id, mesh)).collect();
        let instances = source.into_iter().map(|item| RemodelingComponentInstance {
            id: item.id, component_id: item.component, translation: item.translation.map(f64::from),
            rotation_wxyz: if item.quarter_turn { [std::f64::consts::FRAC_1_SQRT_2, 0.0, 0.0, std::f64::consts::FRAC_1_SQRT_2] } else { [1.0, 0.0, 0.0, 0.0] },
            scale: [1.0; 3],
        }).collect();
        let prepared = semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::prepare_remodeling_component_assembly(&definitions, instances).map_err(|_| Fault::from("remodeling.example.invalid-assembly"))?;
        let mut mesh = semio_framework::MeshData::default();
        for instance in &prepared.assembly().instances {
            let part = &definitions.iter().find(|(id, _, _)| id == &instance.component_id).ok_or_else(|| Fault::from("remodeling.example.invalid-component"))?.2;
            let base = mesh.positions.len() as u32 / 3;
            let quarter_turn = instance.rotation_wxyz[3] != 0.0;
            for point in part.positions.chunks_exact(3) {
                let point = if quarter_turn { [-point[1], point[0], point[2]] } else { [point[0], point[1], point[2]] };
                mesh.positions.extend(point.into_iter().zip(instance.translation).map(|(value, offset)| value + offset as f32));
            }
            mesh.indices.extend(part.indices.iter().map(|index| base + *index));
        }
        semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::seed_remodeling_mesh(&mut next, &mesh).map_err(|_| Fault::from("remodeling.example.invalid-mesh"))?;
        let (assembly, children) = prepared.into_parts();
        for (id, child) in children.into_entries() {
            if next.durable_artifacts.get(&id).is_none() { next.durable_artifacts.cold_insert(id, child); }
        }
        next.component_assembly = Some(assembly);
    }
    match &next == doc.snapshot {
        true => Ok(Emit::default()),
        false => Ok(Emit { effects: vec![semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::reset_document_effect(&next)], ..Default::default() }),
    }
}

fn authored_component_mesh(solids: &[[[f32; 3]; 2]]) -> semio_framework::MeshData {
    let mut mesh = semio_framework::MeshData::default();
    for [low, high] in solids {
        let base = mesh.positions.len() as u32 / 3;
        for [x, y, z] in [[0,0,0],[1,0,0],[1,1,0],[0,1,0],[0,0,1],[1,0,1],[1,1,1],[0,1,1]] {
            mesh.positions.extend([if x == 0 { low[0] } else { high[0] }, if y == 0 { low[1] } else { high[1] }, if z == 0 { low[2] } else { high[2] }]);
        }
        mesh.indices.extend([0,2,1,0,3,2,4,5,6,4,6,7,0,1,5,0,5,4,1,2,6,1,6,5,2,3,7,2,7,6,3,0,4,3,4,7].map(|index| base + index));
    }
    mesh
}

/// 🎞️ The media an example's DSL declares but cannot carry: `RemodelingSnapshot::assets` names pixel content a `.dsl.semio` document
/// only references by asset id, so a selected example whose frames are committed PNGs loads each frame as asset-handle and durable
/// content, the same content a file-picker drop mints. The synthetic orbit ships frames; authored component examples materialize their schematic meshes separately.
fn example_media_content(example_id: &str, next: &mut RemodelingSnapshot) {
    use semio_s_artifact_remodel_remodeling_examples::examples::synthetic_orbit;
    if example_id != synthetic_orbit::ID {
        return;
    }
    for &(asset_id, bytes) in synthetic_orbit::frames() {
        let (width, height) = decode_still_image(synthetic_orbit::FRAME_MIME, bytes).map_or((0, 0), |image| (image.width, image.height));
        let asset = ImageAsset { mime: synthetic_orbit::FRAME_MIME.to_string(), data: base64_codec::base64_standard_encode(bytes), width, height };
        let Some(artifact) = durable_remodeling_asset(&asset) else { continue };
        let handle = store_remodeling_asset(asset_id, &asset);
        next.durable_artifacts.cold_insert(handle.child_id.clone(), artifact);
        next.assets.cold_insert(asset_id.to_string(), handle);
    }
}

//#endregion 🔖️Handler

//#region 🧪️Tests
//#endregion 🧪️Tests
