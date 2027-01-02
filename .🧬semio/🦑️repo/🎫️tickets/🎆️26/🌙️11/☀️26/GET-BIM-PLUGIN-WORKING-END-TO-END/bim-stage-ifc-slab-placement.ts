import assert from "node:assert/strict";
import { readFile,mkdir,writeFile } from "node:fs/promises";
import { join } from "node:path";
const generated=join(import.meta.dirname,"🗑️generated"),guard=join(generated,"bim-ifc-column-reader-guard-stage"),mapped=join(generated,"bim-ifc-column-mapped-body-stage"),sha=(b:Uint8Array|string)=>Bun.SHA256.hash(b,"hex");
const g=await readFile(join(guard,"review.json")),m=await readFile(join(mapped,"review.json"));
const baseReviewSha256="59ed9ce01a54e7e982a076a67d96b89719b98ba13cae56797bf2920a7f257e33",mappedPin="3e4ca14e6a7d6076ed79c6df44308de1370eeda52606e26ea49838f1888097eb";
assert.equal(sha(g),baseReviewSha256);assert.equal(sha(m),mappedPin);assert.equal(JSON.parse(g.toString()).baseReviewSha256,mappedPin);
const rows=JSON.parse(m.toString()).changes;
const elements=rows.find((x:any)=>x.path.endsWith("🏗️elements/🦀️.rs")),notes=rows.find((x:any)=>x.path.endsWith("🗒️notes/🦀️.rs"));assert.ok(elements&&notes);
assert.equal(elements.after,"1ee73146b126bd9b60f5884488a08b4209e0a71bbcc2ae8a47cf420b24358ee2");
assert.equal(notes.after,"8b593141e9d5c2b9f4708284352c88830d97c8e9edc88532ca92d21e8ffe54b2");
const files=[elements,notes],texts=await Promise.all(files.map(async row=>{const b=await readFile(join(mapped,row.after));assert.equal(sha(b),row.after);return b.toString()}));
const replace=(s:string,a:string,b:string)=>{assert.equal(s.split(a).length,2,"unique source anchor: "+a.slice(0,100));return s.replace(a,b)};
texts[0]=replace(texts[0],`use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::import::ifc::reader::{opt_text, text, Loop, Section};`,`use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::import::ifc::reader::{opt_text, text, Extrusion, Loop, Section};
use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::import::ifc::frames::Rigid;`);
texts[0]=replace(texts[0],`fn slab(i: &mut Import<'_>, ifc: u64, args: &[Part21Value]) {`,`fn slab_body_frame(product: &Rigid, body: &Extrusion) -> Option<(Rigid, f64, f64)> {
    let solid = body.position.transformed_by(product);
    let frame = body.profile_frame.transformed_by(&solid);
    let vector = solid.vector(body.direction);
    let length = (vector[0] * vector[0] + vector[1] * vector[1] + vector[2] * vector[2]).sqrt();
    if !body.depth.is_finite() || body.depth <= 0.0 || !length.is_finite() || length <= 1e-12 ||
        !frame.origin.iter().chain(frame.x.iter()).chain(frame.y.iter()).chain(frame.z.iter()).all(|v| v.is_finite()) ||
        frame.z[0].abs() > 1e-9 || frame.z[1].abs() > 1e-9 || (frame.z[2] - 1.0).abs() > 1e-9 ||
        (vector[0] / length).abs() > 1e-9 || (vector[1] / length).abs() > 1e-9 || (vector[2] / length).abs() < 1.0 - 1e-9 {
        return None;
    }
    let top = frame.origin[2] + if vector[2] > 0.0 { body.depth } else { 0.0 };
    Some((frame, top, body.depth))
}

fn slab(i: &mut Import<'_>, ifc: u64, args: &[Part21Value]) {`);
texts[0]=replace(texts[0],`    let to_building = i.in_building(&args[5], &storey);
    let map = |point: [f64; 2]| {
        let world = to_building.point(body.position.point([point[0], point[1], 0.0]));
        Point2 { x: world[0], y: world[1] }
    };
    let (outer, holes) = match &body.section {
        Section::Outline { outer, holes } => (outer.clone(), holes.clone()),
        Section::Rectangle { centre, width, depth } => (vec![([centre[0] - width / 2.0, centre[1] - depth / 2.0], 0.0), ([centre[0] + width / 2.0, centre[1] - depth / 2.0], 0.0), ([centre[0] + width / 2.0, centre[1] + depth / 2.0], 0.0), ([centre[0] - width / 2.0, centre[1] + depth / 2.0], 0.0)], Vec::new()),`,`    let to_building = i.in_building(&args[5], &storey);
    let Some((frame, top, thickness)) = slab_body_frame(&to_building, &body) else {
        i.skip("IFCSLAB", &label_text, "unsupported-slab-frame");
        return;
    };
    let map = |point: [f64; 2]| {
        let world = frame.point([point[0], point[1], 0.0]);
        Point2 { x: world[0], y: world[1] }
    };
    let (outer, holes) = match &body.section {
        Section::Outline { outer, holes } => (outer.clone(), holes.clone()),
        Section::Rectangle { width, depth, .. } => (vec![([-width / 2.0, -depth / 2.0], 0.0), ([width / 2.0, -depth / 2.0], 0.0), ([width / 2.0, depth / 2.0], 0.0), ([-width / 2.0, depth / 2.0], 0.0)], Vec::new()),`);
texts[0]=replace(texts[0],`    let thickness = body.depth * body.direction[2].abs();
    let top = to_building.point(body.position.origin)[2] + thickness;
    let elevation = i.levels.get(&storey).map_or(0.0, |level| level.elevation);`,`    let elevation = i.levels.get(&storey).map_or(0.0, |level| level.elevation);`);
texts[1]=replace(texts[1],`    ("IFCCOLUMN", "column", "Stütze"),`,`    ("IFCCOLUMN", "column", "Stütze"),
    ("IFCSLAB", "slab", "Decke"),`);
texts[1]=replace(texts[1],`    ("unsupported-column-frame",`,`    ("unsupported-slab-frame", "its slab orientation or extrusion is unsupported", "die Ausrichtung oder Extrusion der Decke wird nicht unterstützt"),
    ("unsupported-column-frame",`);
const out=join(generated,"bim-ifc-slab-placement-stage");await mkdir(out,{recursive:true});const changes=[];
for(let n=0;n<files.length;n++){const after=sha(texts[n]);await writeFile(join(out,after),texts[n]);changes.push({path:files[n].path,before:files[n].after,after,source:"object",stage:"guest"});}
const result=JSON.stringify({schema:"semio.bim.source-layer-review/v1",baseReviewSha256,objectParentReviewSha256:mappedPin,changes},null,2)+"\n";
await writeFile(join(out,"review.json"),result);console.log(JSON.stringify({reviewSha256:sha(result),changes}));
