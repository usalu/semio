import assert from "node:assert/strict";
import { readFile,mkdir,writeFile } from "node:fs/promises";
import { join } from "node:path";
import { createTwoFilesPatch,applyPatch,parsePatch } from "diff";
const ticket=import.meta.dirname,generated=join(ticket,"🗑️generated"),sha=(b:Uint8Array|string)=>Bun.SHA256.hash(b,"hex");
const receipt=await readFile(join(generated,"bim-release-review-r09-ifc-44ce7c8f64b0ff6bfdb9.json")),baseReviewSha256="44ce7c8f64b0ff6bfdb97f10fbe3141fc0f912b51362a1bc44e5b36c8059475b";
assert.equal(sha(receipt),baseReviewSha256);const rows=JSON.parse(receipt.toString()).changes;assert.equal(rows.length,106);
const wallRow=rows.find((r:any)=>r.path.endsWith("🧱️walls/🦀️.rs")),noteRow=rows.find((r:any)=>r.path.endsWith("🗒️notes/🦀️.rs"));
assert.equal(wallRow.after,"562207a28f39f0dc5749684425e624177188042fbd24681de25867e8125ae5e2");assert.equal(noteRow.after,"3d76754d7176f6ae076836dc654d294449c685ab3e461d20dcabd8b4cd9ed23f");
const native=await readFile(join(generated,"bim-candidate-source-1625.json"));assert.equal(sha(native),"94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01");
const nativeRoot=JSON.parse(native.toString()).root,wall0=await readFile(join(nativeRoot,wallRow.path)),notes0=await readFile(join(generated,"bim-ifc-world-placement-stage","95f5cae4e616b4ea10cf8a5528b19c097166db74958c20b6e3799db52595a86d"));
assert.equal(sha(wall0),wallRow.before);assert.equal(sha(notes0),"95f5cae4e616b4ea10cf8a5528b19c097166db74958c20b6e3799db52595a86d");
const wallPatch=await readFile(join(generated,"bim-ifc-wall-body-patch","input.patch"));assert.equal(sha(wallPatch),"ba32363016315068ece712bc64a11940a9a83bff507d3ced6fb1b9546d4033fc");
const beamPatch=await readFile(join(generated,"bim-ifc-beam-body-patch","input.patch"));assert.equal(sha(beamPatch),"7daabfd0a6af864ed28d2a07361abf00bc3741e6661a70c430b24202e5853e82");
const wp=parsePatch(wallPatch.toString()),bp=parsePatch(beamPatch.toString());
const wall1=applyPatch(wall0.toString(),wp[0]),notes1=applyPatch(notes0.toString(),wp[1]);assert.equal(typeof wall1,"string");assert.equal(typeof notes1,"string");
const notes2=applyPatch(notes1 as string,bp[1]);assert.equal(typeof notes2,"string");assert.equal(sha(wall1 as string),wallRow.after);assert.equal(sha(notes2 as string),noteRow.after);
const before=[wall1 as string,notes2 as string],after=[...before],replace=(s:string,a:string,b:string)=>{assert.equal(s.split(a).length,2,"unique source anchor: "+a.slice(0,100));return s.replace(a,b)};
after[0]=replace(after[0],`fn opening(i: &mut Import<'_>, host_ifc: u64, opening_ifc: u64) {`,`fn straight_opening_body(i: &Import<'_>, wall: &Wall, product: &Rigid, body: &Extrusion) -> Option<([f64; 3], f64, f64, f64)> {
    let Axis::Line { start, end } = &wall.axis else { return None };
    let Section::Rectangle { width, depth, .. } = &body.section else { return None };
    if !width.is_finite() || *width <= 0.0 || !depth.is_finite() || *depth <= 0.0 || !body.depth.is_finite() || body.depth <= 0.0 { return None; }
    let solid = body.position.transformed_by(product);
    let frame = body.profile_frame.transformed_by(&solid);
    let vector = solid.vector(body.direction);
    let magnitude = (vector[0] * vector[0] + vector[1] * vector[1] + vector[2] * vector[2]).sqrt();
    let dx = end.x - start.x;
    let dy = end.y - start.y;
    let length = dx.hypot(dy);
    if !magnitude.is_finite() || magnitude <= 1e-12 || !length.is_finite() || length <= 1e-12 ||
        !frame.origin.iter().chain(frame.x.iter()).chain(frame.y.iter()).chain(frame.z.iter()).all(|value| value.is_finite()) ||
        frame.z[0].abs() > 1e-9 || frame.z[1].abs() > 1e-9 || (frame.z[2] - 1.0).abs() > 1e-9 ||
        (vector[0] / magnitude).abs() > 1e-9 || (vector[1] / magnitude).abs() > 1e-9 || (vector[2] / magnitude).abs() < 1.0 - 1e-9 { return None; }
    let tangent = [dx / length, dy / length];
    if (frame.x[0] * tangent[0] + frame.x[1] * tangent[1]).abs() < 1.0 - 1e-9 { return None; }
    let delta = [frame.origin[0] - start.x, frame.origin[1] - start.y];
    let along = delta[0] * tangent[0] + delta[1] * tangent[1];
    let lateral = -delta[0] * tangent[1] + delta[1] * tangent[0];
    let offsets = offsets_of(&i.model, wall);
    if along - width / 2.0 < -1e-9 || along + width / 2.0 > length + 1e-9 ||
        lateral - depth / 2.0 > -offsets.right + 1e-9 || lateral + depth / 2.0 < offsets.left - 1e-9 { return None; }
    let origin = [frame.origin[0], frame.origin[1], frame.origin[2] - if vector[2] < 0.0 { body.depth } else { 0.0 }];
    Some((origin, *width, body.depth, semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::import::ifc::frames::snap(along)))
}

fn opening(i: &mut Import<'_>, host_ifc: u64, opening_ifc: u64) {`);
const begin=after[0].indexOf("fn opening(i:"),end=after[0].indexOf("/// 🧱️ Reads every wall",begin);assert.ok(begin>=0&&end>begin);let part=after[0].slice(begin,end);
part=replace(part,`    let to_building = i.in_building(&args[5], &storey);
    let origin = to_building.point(body.position.origin);
    let width = match body.section {
        Section::Rectangle { width, .. } => width,
        _ => {
            i.skip("IFCOPENINGELEMENT", &id, "profile-not-rectangle");
            return;
        }
    };
    let height = body.depth * body.direction[2].abs();
    let segment = match &axis {
        Axis::Line { start, end } => BulgeSeg::line(Point::new(start.x, start.y), Point::new(end.x, end.y)),
        Axis::Arc { start, end, bulge } => BulgeSeg::new(Point::new(start.x, start.y), Point::new(end.x, end.y), *bulge),
    };
    let offset = semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::import::ifc::frames::snap(segment.closest(Point::new(origin[0], origin[1])).t * segment.length());`,`    let straight_wall = i.model.walls.get(&host).filter(|wall| matches!(&wall.axis, Axis::Line { .. }));
    let (origin, width, height, offset) = if let Some(wall) = straight_wall {
        let Some(to_building) = args.get(5).and_then(|placement| i.checked_in_building(placement, &storey)) else {
            i.skip("IFCOPENINGELEMENT", &id, "invalid-ifc-placement");
            return;
        };
        let Some(values) = straight_opening_body(i, wall, &to_building, &body) else {
            i.skip("IFCOPENINGELEMENT", &id, "unsupported-opening-body");
            return;
        };
        values
    } else {
        let to_building = i.in_building(&args[5], &storey);
        let origin = to_building.point(body.position.origin);
        let width = match &body.section {
            Section::Rectangle { width, .. } => *width,
            _ => { i.skip("IFCOPENINGELEMENT", &id, "profile-not-rectangle"); return; }
        };
        let height = body.depth * body.direction[2].abs();
        let segment = match &axis {
            Axis::Line { start, end } => BulgeSeg::line(Point::new(start.x, start.y), Point::new(end.x, end.y)),
            Axis::Arc { start, end, bulge } => BulgeSeg::new(Point::new(start.x, start.y), Point::new(end.x, end.y), *bulge),
        };
        let offset = semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::import::ifc::frames::snap(segment.closest(Point::new(origin[0], origin[1])).t * segment.length());
        (origin, width, height, offset)
    };`);
after[0]=after[0].slice(0,begin)+part+after[0].slice(end);
after[1]=replace(after[1],`    ("IFCBEAM", "beam", "Träger"),`,`    ("IFCBEAM", "beam", "Träger"),
    ("IFCOPENINGELEMENT", "opening", "Öffnung"),`);
after[1]=replace(after[1],`    ("unsupported-beam-body",`,`    ("unsupported-opening-body", "its opening geometry or placement is unsupported", "die Öffnungsgeometrie oder Platzierung wird nicht unterstützt"),
    ("unsupported-beam-body",`);
const files=[wallRow.path,noteRow.path],patch=files.map((name,n)=>createTwoFilesPatch("a/"+name,"b/"+name,before[n],after[n],"","",{context:3})).join("");
for(let n=0;n<files.length;n++)assert.equal(applyPatch(before[n],createTwoFilesPatch("a/"+files[n],"b/"+files[n],before[n],after[n],"","",{context:3})),after[n]);
const out=join(generated,"bim-ifc-opening-body-patch");await mkdir(out,{recursive:true});await writeFile(join(out,"input.patch"),patch);
const result=JSON.stringify({schema:"semio.bim.source-patch-stage/v1",baseReviewSha256,patchSha256:sha(patch),files:files.map((path,n)=>({path,pre:sha(before[n]),post:sha(after[n])}))},null,2)+"\n";
await writeFile(join(out,"patch-stage.json"),result);console.log(JSON.stringify({descriptorSha256:sha(result),patchSha256:sha(patch),files:files.map((path,n)=>({path,pre:sha(before[n]),post:sha(after[n])}))}));
