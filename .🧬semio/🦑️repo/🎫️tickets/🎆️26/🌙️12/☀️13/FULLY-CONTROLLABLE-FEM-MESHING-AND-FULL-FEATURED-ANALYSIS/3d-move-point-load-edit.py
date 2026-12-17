from pathlib import Path
import json
base=Path('✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets')
m=base/'🕸️mesh/🧬️schema/🧬️mutations/🧭️move-selection'
def edit(p,a,b):
 s=p.read_text(encoding='utf-8'); assert a in s,(p,a); p.write_text(s.replace(a,b,1),encoding='utf-8')
p=m/'🧬️schema/🔣️.json'; s=p.read_text(encoding='utf-8'); s=s.replace('"solidIds": 1 }','"solidIds": 1, "pointLoadIds": 1 }'); needle='    "nodeIds": {'; s=s.replace(needle,'    "pointLoadIds": { "type": "array", "items": { "type": "string" }, "uniqueItems": true },\n'+needle,1); p.write_text(s,encoding='utf-8')
p=m/'🦀️.rs'; edit(p,'use semio_s_artifact_fem_3d_mesh_solids::','use semio_s_artifact_fem_3d_load::standards::v1::subsets::any::schema::mutations::change_load::ChangeLoad;\nuse semio_s_artifact_fem_3d_mesh_solids::'); edit(p,'    pub solid_ids: Vec<String>,','    pub solid_ids: Vec<String>,\n    #[value(default, skip_serializing_if = "Vec::is_empty")]\n    pub point_load_ids: Vec<String>,'); edit(p,'repeated(&self.node_ids).or_else(|| repeated(&self.solid_ids)).map','repeated(&self.node_ids).or_else(|| repeated(&self.solid_ids)).or_else(|| repeated(&self.point_load_ids)).map'); s=p.read_text(encoding='utf-8'); s=s.replace('+ From<ChangeSolid>, {','+ From<ChangeSolid> + From<ChangeLoad>, {'); p.write_text(s,encoding='utf-8')
p=base/'🕸️mesh/🧬️schema/🧬️mutations/📦️packages/🦀️rust/Cargo.toml'; edit(p,'[dependencies]','[dependencies]\nsemio-s-artifact-fem-3d-load = { workspace = true }')
p=m/'↩️inverse/🦀️.rs'; edit(p,'use super::MoveSelection;','use super::MoveSelection;\nuse semio_s_artifact_fem_3d_load::standards::v1::subsets::any::schema::mutations::change_load::ChangeLoad;'); edit(p,'From<ChangeNode> + From<ChangeSolid>>','From<ChangeNode> + From<ChangeSolid> + From<ChangeLoad>>'); edit(p,'    let mut rows: Vec<_> = nodes.chain(solids).collect();','    let loads = inverse.load_cases.into_iter().flat_map(|delta| delta.modified).flat_map(|case| {\n        let case_id = case.id;\n        case.patch.loads.into_iter().flat_map(|delta| delta.modified).map(move |row| Op::from(ChangeLoad { case_id: case_id.clone(), id: row.id, patch: row.patch, destination_case_id: None, destination_index: None }))\n    });\n    let mut rows: Vec<_> = nodes.chain(solids).chain(loads).collect();')
p=m/'🔺️diff/🦀️.rs'; edit(p,'use super::MoveSelection;','use super::MoveSelection;\nuse semio_s_artifact_fem_3d_diff::standards::v1::subsets::any::schema::diff::{Fem3dLoadCasePatch, Fem3dLoadCasesDelta, Fem3dLoadCasesModification, Fem3dLoadPatch, Fem3dLoadsDelta, Fem3dLoadsModification};\nuse semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemLoad;'); edit(p,'    let moved_nodes: Vec<_>','    let supplied: HashSet<_> = payload.point_load_ids.iter().map(String::as_str).collect();\n    let present_solids: HashSet<_> = solids.iter().map(|solid| solid.id.as_str()).collect();\n    let actual: HashSet<_> = base.load_cases.iter().flat_map(|case| case.loads.iter()).filter_map(|load| match load {\n        FemLoad::Point { id, solid_id, .. } if present_solids.contains(solid_id.as_str()) => Some(id.as_str()),\n        _ => None,\n    }).collect();\n    if supplied != actual {\n        return protocol::MutationOutcome::error("mutation.target-missing", "The attached point-load roster changed.".to_string(), payload.point_load_ids.clone());\n    }\n    let moved_nodes: Vec<_>'); marker='    let patched_nodes: Vec<Fem3dNodesModification>'; insertion='''    let followed_ids: HashSet<_> = followed.iter().filter(|(_, mapped)| mapped.is_some()).map(|(solid, _)| solid.id.as_str()).collect();
    let mut patched_cases = Vec::new();
    for case in &base.load_cases {
        let mut modified = Vec::new();
        for load in &case.loads {
            if let FemLoad::Point { id, solid_id, x, y, z, .. } = load {
                if !supplied.contains(id.as_str()) || !followed_ids.contains(solid_id.as_str()) { continue; }
                let [nx, ny, nz] = payload.map([*x, *y, *z]);
                if ![nx, ny, nz].iter().all(|value| value.is_finite()) {
                    return protocol::MutationOutcome::fatal("mutation.invariant", "A moved point load has non-finite coordinates.".to_string(), [id.clone()]);
                }
                if [nx, ny, nz] != [*x, *y, *z] {
                    modified.push(Fem3dLoadsModification { id: id.clone(), patch: Fem3dLoadPatch::Point { solid_id: None, x: (nx != *x).then_some(nx), y: (ny != *y).then_some(ny), z: (nz != *z).then_some(nz), fx: None, fy: None, fz: None } });
                }
            }
        }
        if !modified.is_empty() {
            patched_cases.push(Fem3dLoadCasesModification { id: case.id.clone(), patch: Fem3dLoadCasePatch { loads: Some(Fem3dLoadsDelta { modified, ..Default::default() }), ..Default::default() } });
        }
    }
'''; edit(p,marker,insertion+marker); edit(p,'patched_nodes.is_empty() && patched_solids.is_empty()','patched_nodes.is_empty() && patched_solids.is_empty() && patched_cases.is_empty()'); edit(p,'        nodes: (!patched_nodes.is_empty())','        load_cases: (!patched_cases.is_empty()).then(|| Fem3dLoadCasesDelta { modified: patched_cases, ..Default::default() }),\n        nodes: (!patched_nodes.is_empty())')
p=base/'🌐️any/✏️editor/🕹️interaction/🧭️gumball/🦀️.rs'; edit(p,'    let identity = MoveSelection { node_ids: targets.node_ids, solid_ids: targets.solid_ids,','    let selected_solids: HashSet<_> = targets.solid_ids.iter().map(String::as_str).collect();\n    let point_load_ids = doc.load_cases.iter().flat_map(|case| case.loads.iter()).filter_map(|load| match load {\n        FemLoad::Point { id, solid_id, .. } if selected_solids.contains(solid_id.as_str()) => Some(id.clone()),\n        _ => None,\n    }).collect();\n    let identity = MoveSelection { node_ids: targets.node_ids, solid_ids: targets.solid_ids, point_load_ids,')
p=base/'🌐️any/🧬️schema/🧬️mutations/🟦️.ts'; edit(p,'export interface MoveSelection {\n  nodeIds: string[];','export interface MoveSelection {\n  pointLoadIds?: string[];\n  nodeIds: string[];')
p=base/'🌐️any/🧬️schema/🧬️mutations/🔗️.graphql'; edit(p,'type Fem3dMoveSelection {\n','type Fem3dMoveSelection {\n  pointLoadIds: [String!]\n')
p=base/'🌐️any/🧬️schema/🧬️mutations/🛰️.proto'; edit(p,'message Fem3dMoveSelection {\n','message Fem3dMoveSelection {\n  repeated string point_load_ids = 16;\n')
