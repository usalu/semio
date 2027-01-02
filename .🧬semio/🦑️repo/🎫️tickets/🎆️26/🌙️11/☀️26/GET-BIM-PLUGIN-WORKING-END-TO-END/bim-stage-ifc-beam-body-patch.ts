import assert from "node:assert/strict";
import { readFile,mkdir,writeFile } from "node:fs/promises";
import { join } from "node:path";
import { createTwoFilesPatch,applyPatch,parsePatch } from "diff";
const ticket=import.meta.dirname,generated=join(ticket,"🗑️generated"),sha=(b:Uint8Array|string)=>Bun.SHA256.hash(b,"hex");
const review=await readFile(join(generated,"bim-release-review-r09-ifc-eccf13afcf658c51e658.json"));
const baseReviewSha256="eccf13afcf658c51e65871204dd3596d0088cc80241372a247bc94f4fdfb8dbf";assert.equal(sha(review),baseReviewSha256);const rows=JSON.parse(review.toString()).changes;assert.equal(rows.length,106);
const elements=rows.find((r:any)=>r.path.endsWith("🏗️elements/🦀️.rs")),notes=rows.find((r:any)=>r.path.endsWith("🗒️notes/🦀️.rs"));
assert.equal(elements.after,"3c48092348c0698c0e82e8e3cec0a8fe2e3ecbc9cefbaa4d3cae7b1ede7c2015");assert.equal(notes.after,"537a85c60d5cef14abd21a6cd635e3a43b2a8d386aa5191b3b8ee36e2d0698cf");
const elementBytes=await readFile(join(generated,"bim-ifc-world-placement-stage",elements.after));assert.equal(sha(elementBytes),elements.after);
const noteBefore=await readFile(join(generated,"bim-ifc-world-placement-stage","95f5cae4e616b4ea10cf8a5528b19c097166db74958c20b6e3799db52595a86d"));
const wallPatch=await readFile(join(generated,"bim-ifc-wall-body-patch","input.patch"));assert.equal(sha(wallPatch),"ba32363016315068ece712bc64a11940a9a83bff507d3ced6fb1b9546d4033fc");
const noteText=applyPatch(noteBefore.toString(),parsePatch(wallPatch.toString())[1]);assert.equal(typeof noteText,"string");assert.equal(sha(noteText as string),notes.after);
const before=[elementBytes.toString(),noteText as string],after=[...before],replace=(s:string,a:string,b:string)=>{assert.equal(s.split(a).length,2,"unique source anchor: "+a.slice(0,100));return s.replace(a,b)};
after[0]=replace(after[0],`fn beam(i: &mut Import<'_>, ifc: u64, args: &[Part21Value]) {`,`fn rectangular_beam_frame(product: &Rigid, body: &Extrusion) -> Option<(Point2, Point2, f64, Profile)> {
    let Section::Rectangle { width, depth, .. } = &body.section else { return None };
    if !width.is_finite() || *width <= 0.0 || !depth.is_finite() || *depth <= 0.0 || !body.depth.is_finite() || body.depth <= 0.0 { return None; }
    let solid = body.position.transformed_by(product);
    let frame = body.profile_frame.transformed_by(&solid);
    let vector = solid.vector(body.direction);
    let length = (vector[0] * vector[0] + vector[1] * vector[1] + vector[2] * vector[2]).sqrt();
    if !length.is_finite() || length <= 1e-12 ||
        !frame.origin.iter().chain(frame.x.iter()).chain(frame.y.iter()).chain(frame.z.iter()).all(|value| value.is_finite()) { return None; }
    let direction = vector.map(|value| value / length);
    if direction[2].abs() > 1e-9 || (0..3).map(|n| frame.z[n] * direction[n]).sum::<f64>().abs() < 1.0 - 1e-9 { return None; }
    let left = [-direction[1], direction[0], 0.0];
    let x_left = (0..3).map(|n| frame.x[n] * left[n]).sum::<f64>().abs();
    let y_left = (0..3).map(|n| frame.y[n] * left[n]).sum::<f64>().abs();
    let (lateral, vertical) = if x_left > 1.0 - 1e-9 && frame.y[2].abs() > 1.0 - 1e-9 {
        (*width, *depth)
    } else if y_left > 1.0 - 1e-9 && frame.x[2].abs() > 1.0 - 1e-9 {
        (*depth, *width)
    } else {
        return None;
    };
    let start = Point2 { x: frame.origin[0], y: frame.origin[1] };
    let end = Point2 { x: start.x + direction[0] * body.depth, y: start.y + direction[1] * body.depth };
    Some((start, end, frame.origin[2] + vertical / 2.0, Profile::Rectangle { width: lateral, depth: vertical }))
}

fn beam(i: &mut Import<'_>, ifc: u64, args: &[Part21Value]) {`);
const beamStart=after[0].indexOf("fn beam(i:"),beamEnd=after[0].indexOf("fn space(i:",beamStart);assert.ok(beamStart>=0&&beamEnd>beamStart);let beam=after[0].slice(beamStart,beamEnd);
beam=replace(beam,`    let Some(profile) = profile_of(&body.section) else { return };
    let id = i.identity(ifc);
    let to_building = i.in_building(&args[5], &storey);`,`    let id = i.identity(ifc);
    let Some(to_building) = args.get(5).and_then(|placement| i.checked_in_building(placement, &storey)) else {
        i.skip("IFCBEAM", &label_text, "invalid-ifc-placement");
        return;
    };
    let Some((start, end, top, profile)) = rectangular_beam_frame(&to_building, &body) else {
        i.skip("IFCBEAM", &label_text, "unsupported-beam-body");
        return;
    };`);
beam=replace(beam,`        Some(known) => {
            if let Some(BeamType { profile: target @ Profile::Custom { .. }, .. }) = i.model.beam_types.get_mut(&known) {
                if matches!(target, Profile::Custom { outline } if outline.is_empty()) {
                    *target = profile.clone();
                }
            }
            known
        }`,`        Some(known) => {
            let existing = i.model.beam_types.get(&known).expect("known beam type");
            if existing.profile == profile {
                known
            } else {
                let zero_rectangle = matches!(&existing.profile, Profile::Rectangle { width, depth } if *width == 0.0 && *depth == 0.0);
                let empty_custom = matches!(&existing.profile, Profile::Custom { outline } if outline.is_empty());
                let name = existing.name.clone();
                let material = existing.material.clone();
                let implicit_rectangle = zero_rectangle
                    && i.doc.index.types.get(&ifc).and_then(|id| i.doc.args(*id, "IFCBEAMTYPE")).is_some_and(|args| {
                        let rows = crate::standards::v1::subsets::any::io::import::ifc::data::type_authoring(&i.doc, args);
                        ["ProfileKind", "Width", "Depth", "Diameter", "Web", "Flange", "Family"].iter().all(|key| !rows.contains_key(*key))
                    });
                if implicit_rectangle || empty_custom {
                    i.model.beam_types.get_mut(&known).expect("known beam type").profile = profile.clone();
                    known
                } else {
                    let adjusted = BeamType { name, material, profile: profile.clone() };
                    let prior = i.model.beam_types.iter().find(|(_, kind)| **kind == adjusted).map(|(id, _)| id.clone());
                    prior.unwrap_or_else(|| {
                        let id = Import::unused("bt-imported", |candidate| i.model.beam_types.contains_key(candidate));
                        i.model.beam_types.cold_insert(id.clone(), adjusted);
                        id
                    })
                }
            }
        }`);
beam=replace(beam,`    let direction = to_building.vector([body.direction[0], body.direction[1], body.direction[2]]);
    let start = Point2 { x: to_building.origin[0], y: to_building.origin[1] };
    let end = Point2 { x: start.x + direction[0] * body.depth, y: start.y + direction[1] * body.depth };
    let top = to_building.point(body.position.origin)[2] + profile_top(&body.section);
`,``);
after[0]=after[0].slice(0,beamStart)+beam+after[0].slice(beamEnd);
after[1]=replace(after[1],`    ("IFCWALL", "wall", "Wand"),`,`    ("IFCWALL", "wall", "Wand"),
    ("IFCBEAM", "beam", "Träger"),`);
after[1]=replace(after[1],`    ("unsupported-wall-body",`,`    ("unsupported-beam-body", "its beam body shape or orientation is unsupported", "die Trägerkörperform oder Ausrichtung wird nicht unterstützt"),
    ("unsupported-wall-body",`);
const files=[elements.path,notes.path],patch=files.map((name,n)=>createTwoFilesPatch("a/"+name,"b/"+name,before[n],after[n],"","",{context:3})).join("");
for(let n=0;n<files.length;n++)assert.equal(applyPatch(before[n],createTwoFilesPatch("a/"+files[n],"b/"+files[n],before[n],after[n],"","",{context:3})),after[n]);
const out=join(generated,"bim-ifc-beam-body-patch");await mkdir(out,{recursive:true});await writeFile(join(out,"input.patch"),patch);
const result=JSON.stringify({schema:"semio.bim.source-patch-stage/v1",baseReviewSha256,patchSha256:sha(patch),files:files.map((path,n)=>({path,pre:sha(before[n]),post:sha(after[n])}))},null,2)+"\n";
await writeFile(join(out,"patch-stage.json"),result);console.log(JSON.stringify({descriptorSha256:sha(result),patchSha256:sha(patch),files:files.map((path,n)=>({path,pre:sha(before[n]),post:sha(after[n])}))}));
