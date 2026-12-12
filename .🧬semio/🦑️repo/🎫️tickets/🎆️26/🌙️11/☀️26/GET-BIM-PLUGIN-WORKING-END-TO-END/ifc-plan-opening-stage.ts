import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated"), from=join(gen,"sl"), out=join(gen,"sn"), sha=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");
if(existsSync(out))throw Error("candidate exists");
const desc=JSON.parse(readFileSync(join(from,"patch-stage.json"),"utf8")),patch=readFileSync(join(from,"input.patch"),"utf8");
if(sha(patch)!==desc.patchSha256)throw Error("sl changed");
const before=new Map<string,Uint8Array>(desc.files.map((r:{path:string;pre:string})=>{const b=readFileSync(resolve(root,r.path));if(sha(b)!==r.pre)throw Error("preimage changed: "+r.path);return [r.path,b]}));
const {applyToolingPatchImagesV1}=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts"));
const images=applyToolingPatchImagesV1(before,patch);for(const r of desc.files)if(sha(images.get(r.path)!)!==r.post)throw Error("sl postimage changed: "+r.path);
const base="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🏰️walls/", source=base+"🦀️.rs", test=base+"🧪️tests/🔬️unit/🦀️.rs";
const once=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("anchor "+a.slice(0,120));return s.replace(a,b)};
let a=Buffer.from(images.get(source)!).toString("utf8"),b=Buffer.from(images.get(test)!).toString("utf8");
const head=`    let (standard, lifted) = wall_form(wall_row, layout);
    let centre_y = (layout.offset_left - layout.offset_right) / 2.0;
    let frame = inferred.opening_frames.get(id);
    let location_axis = if standard {`;
const replacement=`    let (standard, lifted) = wall_form(wall_row, layout);
    let frame = inferred.opening_frames.get(id).map(|f| OpeningFrameData { origin_z: f.local.origin.z, setback: f.setback, face_front: f.face_front, face_back: f.face_back });
    let geometry = OpeningGeometry { standard, lifted, base_z: layout.base_z, thickness: layout.thickness, centre_y: (layout.offset_left - layout.offset_right) / 2.0, frame };
    emit_opening(x, id, row, host_placement, wall_row, *storey, geometry, inferred.quantities.elements.get(id));
}

/// 🪟️ The placement facts supplied by the owner of the opening frame.
#[derive(Clone, Copy)]
pub struct OpeningFrameData { pub origin_z: f64, pub setback: Option<f64>, pub face_front: f64, pub face_back: f64 }

#[derive(Clone, Copy)]
struct OpeningGeometry { standard: bool, lifted: bool, base_z: f64, thickness: f64, centre_y: f64, frame: Option<OpeningFrameData> }

/// 🧱️ Writes an opening on a planar wall from its owned shape and frame facts.
pub fn opening_from_plan(x: &mut Export<'_>, id: &str, row: &Opening, placement: Option<u64>, shape: &WallShape, base_z: f64, frame: Option<OpeningFrameData>, quantity: Option<&ElementQuantity>) -> Result<(), &'static str> {
    let model = x.model;
    let size = resolve_size(model, row);
    let (Some(host_placement), Some(wall_row)) = (placement, model.walls.get(&row.host)) else {
        x.skip("opening", id, "its host is not a written wall");
        return Ok(());
    };
    if !size.type_found || size.width <= 0.0 || size.height <= 0.0 {
        x.skip("opening", id, "its type is missing or its size is not positive");
        return Ok(());
    }
    if wall_row.base_slab.is_some() || matches!(wall_row.top, TopConstraint::Roof { .. } | TopConstraint::Slab { .. } | TopConstraint::Ceiling { .. }) {
        return Err("its attached body requires the inferred envelope");
    }
    let storey = x.storeys.get(&wall_row.storey).copied().ok_or("its host is not a written wall")?;
    let geometry = OpeningGeometry { standard: matches!(wall_row.axis, Axis::Line { .. }) && !shape.has_joins, lifted: false, base_z, thickness: shape.thickness, centre_y: (shape.offset_left - shape.offset_right) / 2.0, frame };
    emit_opening(x, id, row, host_placement, wall_row, storey, geometry, quantity);
    Ok(())
}

fn emit_opening(x: &mut Export<'_>, id: &str, row: &Opening, host_placement: u64, wall_row: &Wall, storey: StoreyRef, geometry: OpeningGeometry, quantity: Option<&ElementQuantity>) {
    let model = x.model;
    let size = resolve_size(model, row);
    let OpeningGeometry { standard, lifted, base_z, thickness, centre_y, frame } = geometry;
    let location_axis = if standard {`;
a=once(a,head,replacement);
a=once(a,'let base_z = if lifted { 0.0 } else { layout.base_z - storey.elevation };','let base_z = if lifted { 0.0 } else { base_z - storey.elevation };');
a=once(a,'frame.local.origin.z - storey.elevation','frame.origin_z - storey.elevation');
a=once(a,'size.width, layout.thickness);','size.width, thickness);');
a=once(a,'    x.quantify(fill, name, id, |row| vec![Quantity::Length("Height", row.height), Quantity::Length("Width", row.width), Quantity::Area("Area", row.gross_area)]);','    if let Some(row) = quantity {\n        x.links.quantities.push((fill, name, vec![Quantity::Length("Height", row.height), Quantity::Length("Width", row.width), Quantity::Area("Area", row.gross_area)]));\n    }');
b+=`\n#[test]\nfn planned_openings_match_warm_events_including_out_of_bounds_authored_opening() {\n    use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::ifc::writer::Schema;\n    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;\n    use semio_s_artifact_bim_model_wall_geometry::standards::v1::subsets::any::io::export::ifc::context::{Export, StoreyRef};\n    use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::wall_layout::WallShape;\n    use semio_s_artifact_bim_model_tests_5::standards::v1::subsets::any::io::export::ifc::walls::{opening, opening_from_plan, OpeningFrameData};\n    use semio_s_artifact_stdio_contract::part21::Part21Header;\n    let model = house();\n    let inferred = ModelInference::infer(&model).expect("House inference");\n    for (id, original) in &model.openings {\n        let wall = &model.walls[&original.host];\n        let layout = &inferred.wall_layout[&original.host];\n        if !layout.top_profile.is_empty() || !layout.base_profile.is_empty() { continue; }\n        let shape = WallShape { thickness: layout.thickness, length: layout.length, offset_left: layout.offset_left, offset_right: layout.offset_right, plan: None, has_joins: !layout.joins.is_empty() };\n        let frame = inferred.opening_frames.get(id).map(|f| OpeningFrameData { origin_z: f.local.origin.z, setback: f.setback, face_front: f.face_front, face_back: f.face_back });\n        for invalid in [false, true] {\n            let mut row = original.clone();\n            if invalid { row.offset = layout.length + 100.0; }\n            for schema in [Schema::Ifc2x3, Schema::Ifc4] {\n                let mut warm = Export::new(schema, &model, &inferred);\n                let mut cold = Export::new(schema, &model, &inferred);\n                let storey = StoreyRef { ifc: 0, placement: 0, elevation: 0.0 };\n                warm.storeys.insert(wall.storey.clone(), storey);\n                cold.storeys.insert(wall.storey.clone(), storey);\n                warm.links.elements.insert(row.host.clone(), 42);\n                cold.links.elements.insert(row.host.clone(), 42);\n                opening(&mut warm, id, &row, Some(41));\n                opening_from_plan(&mut cold, id, &row, Some(41), &shape, layout.base_z, frame, inferred.quantities.elements.get(id)).expect("plan opening");\n                assert_eq!(format!("{:?}", warm.links.quantities), format!("{:?}", cold.links.quantities));\n                assert_eq!(warm.links.elements, cold.links.elements);\n                assert_eq!(warm.links.contained, cold.links.contained);\n                assert_eq!(warm.ifc.finish(Part21Header::iso_10303_21_minimum()), cold.ifc.finish(Part21Header::iso_10303_21_minimum()), "{id}, invalid {invalid}");\n            }\n        }\n    }\n}\n`;
const modified=new Map([[source,a],[test,b]]);
const section=(p:string,old:string,next:string)=>{if(!old.endsWith("\n")||!next.endsWith("\n")||old.includes("\r")||next.includes("\r"))throw Error("line endings");const x=old.slice(0,-1).split("\n"),y=next.slice(0,-1).split("\n");return `diff --git a/${p} b/${p}\n--- a/${p}\n+++ b/${p}\n@@ -1,${x.length} +1,${y.length} @@\n`+x.map(t=>"-"+t+"\n").join("")+y.map(t=>"+"+t+"\n").join("")};
let count=0;const result=patch.split(/(?=^diff --git )/mu).filter(Boolean).map((part:string)=>{for(const [p,next] of modified)if(part.startsWith(`diff --git a/${p} b/${p}\n`)){count++;return section(p,Buffer.from(before.get(p)!).toString("utf8"),next)}return part}).join("");
if(count!==modified.size)throw Error("section count");
const checked=applyToolingPatchImagesV1(before,result),files=desc.files.map((r:{path:string;pre:string;post:string})=>({...r,post:sha(checked.get(r.path)!)}));
for(const r of files)if(!modified.has(r.path)&&r.post!==desc.files.find((x:{path:string})=>x.path===r.path).post)throw Error("unrelated image changed");
for(const input of desc.inputs??[])if(sha(readFileSync(resolve(root,input.path)))!==input.sha256)throw Error("input changed");
mkdirSync(out);writeFileSync(join(out,"input.patch"),result);writeFileSync(join(out,"patch-stage.json"),JSON.stringify({...desc,patchSha256:sha(result),files},null,2)+"\n");
console.log(JSON.stringify({patchSha256:sha(result),files:files.length,changes:files.filter((r:{path:string})=>modified.has(r.path)),verified:true}));
