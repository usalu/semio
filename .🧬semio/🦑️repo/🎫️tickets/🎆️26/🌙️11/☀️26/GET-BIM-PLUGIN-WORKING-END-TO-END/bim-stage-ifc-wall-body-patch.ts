import assert from "node:assert/strict";
import { readFile,mkdir,writeFile } from "node:fs/promises";
import { join } from "node:path";
import { createTwoFilesPatch,applyPatch } from "diff";
const ticket=import.meta.dirname,generated=join(ticket,"🗑️generated"),sha=(b:Uint8Array|string)=>Bun.SHA256.hash(b,"hex");
const review=await readFile(join(generated,"bim-release-review-r09-ifc-3619def5677240d18287.json"));
const baseReviewSha256="3619def5677240d18287cc9823e6a40354120ac655afbae3f1e52a5e91ec7f72";assert.equal(sha(review),baseReviewSha256);assert.equal(JSON.parse(review.toString()).changes.length,105);
const native=await readFile(join(generated,"bim-candidate-source-1625.json"));assert.equal(sha(native),"94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01");
const root=JSON.parse(native.toString()).root,base="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/";
const wallPath=base+"🚪️io/📥️import/🏗️ifc/🧱️walls/🦀️.rs",notesPath=base+"🚪️io/📤️export/🗒️notes/🦀️.rs";
assert.ok(!JSON.parse(review.toString()).changes.some((r:any)=>r.path===wallPath));
const notesRow=JSON.parse(review.toString()).changes.find((r:any)=>r.path===notesPath);assert.equal(notesRow.after,"95f5cae4e616b4ea10cf8a5528b19c097166db74958c20b6e3799db52595a86d");
const wall=await readFile(join(root,wallPath)),notes=await readFile(join(generated,"bim-ifc-world-placement-stage",notesRow.after));
assert.equal(sha(wall),"c2fa95e0495f8683c3573481c8c2e00946704afc8404fbd22bb7d16c52477eff");assert.equal(sha(notes),notesRow.after);
const before=[wall.toString(),notes.toString()],after=[...before];
const replace=(s:string,a:string,b:string)=>{assert.equal(s.split(a).length,2,"unique source anchor: "+a.slice(0,100));return s.replace(a,b)};
after[0]=replace(after[0],`use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::import::ifc::reader::{real, text, Section};`,`use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::import::ifc::reader::{real, text, Edge, Extrusion, Section};`);
after[0]=replace(after[0],`fn wall(i: &mut Import<'_>, instance_id: u64, args: &[semio_s_artifact_stdio_contract::part21::Part21Value], entity: &str) {`,`fn rectangular_body_axis(product: &Rigid, body: &Extrusion) -> Option<(Edge, f64, f64, f64)> {
    let Section::Rectangle { width, depth, .. } = &body.section else { return None };
    if !width.is_finite() || *width <= 0.0 || !depth.is_finite() || *depth <= 0.0 || !body.depth.is_finite() || body.depth <= 0.0 { return None; }
    let solid = body.position.transformed_by(product);
    let frame = body.profile_frame.transformed_by(&solid);
    let vector = solid.vector(body.direction);
    let length = (vector[0] * vector[0] + vector[1] * vector[1] + vector[2] * vector[2]).sqrt();
    if !length.is_finite() || length <= 1e-12 ||
        !frame.origin.iter().chain(frame.x.iter()).chain(frame.y.iter()).chain(frame.z.iter()).all(|v| v.is_finite()) ||
        frame.z[0].abs() > 1e-9 || frame.z[1].abs() > 1e-9 || (frame.z[2] - 1.0).abs() > 1e-9 ||
        (vector[0] / length).abs() > 1e-9 || (vector[1] / length).abs() > 1e-9 || (vector[2] / length).abs() < 1.0 - 1e-9 {
        return None;
    }
    let local = body.profile_frame.transformed_by(&body.position);
    let start = local.point([-width / 2.0, 0.0, 0.0]);
    let end = local.point([width / 2.0, 0.0, 0.0]);
    let base = frame.origin[2] - if vector[2] < 0.0 { body.depth } else { 0.0 };
    Some((Edge { start: [start[0], start[1]], end: [end[0], end[1]], bulge: 0.0 }, body.depth, base, *depth))
}

fn wall(i: &mut Import<'_>, instance_id: u64, args: &[semio_s_artifact_stdio_contract::part21::Part21Value], entity: &str) {`);
const old=`    let to_building = i.in_building(&args[5], &storey);
    let body = i.doc.body(args);
    let edge = i.doc.axis_edge(args).or_else(|| match body.as_ref().map(|body| &body.section) {
        Some(Section::Rectangle { width, .. }) => Some(semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::import::ifc::reader::Edge { start: [0.0, 0.0], end: [*width, 0.0], bulge: 0.0 }),
        _ => None,
    });
    let attach = set_of(&i.doc, instance_id, ATTACH_SET);
    let elevation = i.levels.get(&storey).map_or(0.0, |level| level.elevation);
    let swept = body.as_ref().map(|body| (body.depth * body.direction[2].abs(), to_building.point(body.position.origin)[2] - elevation));`;
const fresh=`    let axis = i.doc.axis_edge(args);
    let to_building = if axis.is_some() {
        i.in_building(&args[5], &storey)
    } else {
        let Some(frame) = args.get(5).and_then(|placement| i.checked_in_building(placement, &storey)) else {
            i.skip(entity, &label_text, "invalid-ifc-placement");
            return;
        };
        frame
    };
    let body = i.doc.body(args);
    let fallback = if axis.is_none() && matches!(body.as_ref().map(|body| &body.section), Some(Section::Rectangle { .. })) {
        let Some(result) = body.as_ref().and_then(|body| rectangular_body_axis(&to_building, body)) else {
            i.skip(entity, &label_text, "unsupported-wall-body");
            return;
        };
        Some(result)
    } else {
        None
    };
    let edge = axis.or_else(|| fallback.as_ref().map(|(edge, _, _, _)| edge.clone()));
    let attach = set_of(&i.doc, instance_id, ATTACH_SET);
    let elevation = i.levels.get(&storey).map_or(0.0, |level| level.elevation);
    let swept = if let Some((_, height, base, _)) = &fallback {
        Some((*height, *base - elevation))
    } else {
        body.as_ref().map(|body| (body.depth * body.direction[2].abs(), to_building.point(body.position.origin)[2] - elevation))
    };`;
after[0]=replace(after[0],old,fresh);
const anchor=`    let thickness: f64 = layers.iter().map(|layer| layer.thickness).sum();
    let wall_type = wall_type_for(i, instance_id, layers, &set_name);
    let left = match (usage, section) {`;
const insert=`    let thickness: f64 = layers.iter().map(|layer| layer.thickness).sum();
    if let Some((_, _, _, profile_depth)) = &fallback {
        let known = i.doc.index.types.get(&instance_id).and_then(|kind| i.type_ids.get(kind)).and_then(|id| i.model.wall_types.get(id));
        let effective = known.map_or(layers.as_slice(), |kind| kind.layers.as_slice());
        let total: f64 = effective.iter().map(|layer| layer.thickness).sum();
        if effective.is_empty() || !effective.iter().all(|layer| layer.thickness.is_finite() && layer.thickness > 0.0) ||
            !total.is_finite() || (total - profile_depth).abs() > 1e-9 * total.abs().max(profile_depth.abs()).max(1.0) {
            i.skip(entity, &label_text, "unsupported-wall-body");
            return;
        }
    }
    let wall_type = wall_type_for(i, instance_id, layers, &set_name);
    let left = if let Some((_, _, _, depth)) = &fallback { *depth / 2.0 } else { match (usage, section) {`;
after[0]=replace(after[0],anchor,insert);
after[0]=replace(after[0],`        _ => thickness / 2.0,
    };
    let mut row = Wall`,`        _ => thickness / 2.0,
    }};
    let mut row = Wall`);
after[1]=replace(after[1],`    ("IFCSLAB", "slab", "Decke"),`,`    ("IFCSLAB", "slab", "Decke"),
    ("IFCWALL", "wall", "Wand"),
    ("IFCWALLSTANDARDCASE", "wall", "Wand"),`);
after[1]=replace(after[1],`    ("invalid-ifc-placement",`,`    ("unsupported-wall-body", "its wall body geometry, placement or layer width is unsupported", "die Wandkörpergeometrie, Platzierung oder Schichtdicke wird nicht unterstützt"),
    ("invalid-ifc-placement",`);
const files=[wallPath,notesPath];const patch=files.map((name,n)=>createTwoFilesPatch("a/"+name,"b/"+name,before[n],after[n],"","",{context:3})).join("");
for(let n=0;n<files.length;n++){const section=createTwoFilesPatch("a/"+files[n],"b/"+files[n],before[n],after[n],"","",{context:3});assert.equal(applyPatch(before[n],section),after[n]);}
const out=join(generated,"bim-ifc-wall-body-patch");await mkdir(out,{recursive:true});await writeFile(join(out,"input.patch"),patch);
const result=JSON.stringify({schema:"semio.bim.source-patch-stage/v1",baseReviewSha256,patchSha256:sha(patch),files:files.map((path,n)=>({path,pre:sha(before[n]),post:sha(after[n])}))},null,2)+"\n";
await writeFile(join(out,"patch-stage.json"),result);console.log(JSON.stringify({descriptorSha256:sha(result),patchSha256:sha(patch),files:files.map((path,n)=>({path,pre:sha(before[n]),post:sha(after[n])}))}));
