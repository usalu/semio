import assert from "node:assert/strict";
import { readFile,mkdir,writeFile } from "node:fs/promises";
import { join } from "node:path";
import { createTwoFilesPatch,applyPatch,parsePatch } from "diff";
const ticket=import.meta.dirname,generated=join(ticket,"🗑️generated"),sha=(b:Uint8Array|string)=>Bun.SHA256.hash(b,"hex");
const receipt=await readFile(join(generated,"bim-release-review-r09-ifc-7d9cbf037cdf63f94fdb.json")),baseReviewSha256="7d9cbf037cdf63f94fdb3565643780afb44dfb88dcbdc7778854d11736973f1c";
assert.equal(sha(receipt),baseReviewSha256);const rows=JSON.parse(receipt.toString()).changes;assert.equal(rows.length,106);
const native=await readFile(join(generated,"bim-candidate-source-1625.json"));assert.equal(sha(native),"94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01");const root=JSON.parse(native.toString()).root;
const base="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/",roofPath=base+"🚪️io/📥️import/🏗️ifc/⬜️horizontal/🦀️.rs",planPath=base+"🧬️schema/💡️inferences/🗺️plan-linework/🏛️members/🦀️.rs",notesPath=base+"🚪️io/📤️export/🗒️notes/🦀️.rs";
assert.ok(!rows.some((r:any)=>r.path===roofPath||r.path===planPath));const notesRow=rows.find((r:any)=>r.path===notesPath);assert.equal(notesRow.after,"eb155de894f19e41bd61c56a9728d60b026185296e503e3de89f25e1fcf8734c");
const roof=await readFile(join(root,roofPath)),plan=await readFile(join(root,planPath)),notes0=await readFile(join(generated,"bim-ifc-world-placement-stage","95f5cae4e616b4ea10cf8a5528b19c097166db74958c20b6e3799db52595a86d"));
assert.equal(sha(roof),"0da167698849b25cbbf919346c7bd252ed7f77bf353cd3764209c63b6d6f0a1f");assert.equal(sha(plan),"260f012caaa30dc032623bbe9548709cc6888876984c3367ab476335fe0ebbab");assert.equal(sha(notes0),"95f5cae4e616b4ea10cf8a5528b19c097166db74958c20b6e3799db52595a86d");
let noteText=notes0.toString();for(const [dir,pin] of [["bim-ifc-wall-body-patch","ba32363016315068ece712bc64a11940a9a83bff507d3ced6fb1b9546d4033fc"],["bim-ifc-beam-body-patch","7daabfd0a6af864ed28d2a07361abf00bc3741e6661a70c430b24202e5853e82"],["bim-ifc-opening-body-patch","1a2ee428b3481c04f430c9dc37c1688e1469f7c0e8016345736caca583501a7a"]]){const b=await readFile(join(generated,dir,"input.patch"));assert.equal(sha(b),pin);const out=applyPatch(noteText,parsePatch(b.toString())[1]);assert.equal(typeof out,"string");noteText=out as string;}assert.equal(sha(noteText),notesRow.after);
const before=[roof.toString(),plan.toString(),noteText],after=[...before],replace=(s:string,a:string,b:string)=>{assert.equal(s.split(a).length,2,"unique source anchor: "+a.slice(0,100));return s.replace(a,b)};
const old=`fn foreign(i: &mut Import<'_>, ifc: u64, args: &[Part21Value], storey: &str) -> Option<Roof> {
    if args.get(8).and_then(Part21Value::as_enum) != Some("FLAT_ROOF") {
        return None;
    }
    let body = i.doc.body(args)?;
    let Section::Outline { outer, .. } = &body.section else { return None };
    let to_building = i.in_building(&args[5], storey);
    let footprint = outer
        .iter()
        .map(|(point, bulge)| {
            let world = to_building.point(body.position.point([point[0], point[1], 0.0]));
            Vertex { point: Point2 { x: world[0], y: world[1] }, bulge: *bulge }
        })
        .collect();
    let elevation = i.levels.get(storey).map_or(0.0, |level| level.elevation);
    let base_offset = to_building.point(body.position.origin)[2] - elevation;
    let roof_type = roof_type_for(i, ifc, body.depth * body.direction[2].abs());
    Some(Roof { storey: storey.to_string(), roof_type, footprint, shape: RoofShape::Flat, overhang: 0.0, base_offset, phase: phase_of(&i.doc, ifc), name: text(args, 2) })
}`;
const fresh=`fn foreign(i: &mut Import<'_>, ifc: u64, args: &[Part21Value], storey: &str) -> Result<Roof, &'static str> {
    if args.get(8).and_then(Part21Value::as_enum) != Some("FLAT_ROOF") { return Err("no-roof-record"); }
    let body = i.doc.body(args).ok_or("no-roof-record")?;
    let Section::Outline { outer, holes } = &body.section else { return Err("no-roof-record") };
    if !holes.is_empty() || !body.depth.is_finite() || body.depth <= 0.0 { return Err("unsupported-roof-body"); }
    let to_building = args.get(5).and_then(|placement| i.checked_in_building(placement, storey)).ok_or("invalid-ifc-placement")?;
    let solid = body.position.transformed_by(&to_building);
    let frame = body.profile_frame.transformed_by(&solid);
    let vector = solid.vector(body.direction);
    let length = (vector[0] * vector[0] + vector[1] * vector[1] + vector[2] * vector[2]).sqrt();
    if !length.is_finite() || length <= 1e-12 ||
        !frame.origin.iter().chain(frame.x.iter()).chain(frame.y.iter()).chain(frame.z.iter()).all(|value| value.is_finite()) ||
        frame.z[0].abs() > 1e-9 || frame.z[1].abs() > 1e-9 || (frame.z[2] - 1.0).abs() > 1e-9 ||
        (vector[0] / length).abs() > 1e-9 || (vector[1] / length).abs() > 1e-9 || (vector[2] / length).abs() < 1.0 - 1e-9 {
        return Err("unsupported-roof-body");
    }
    let footprint = outer.iter().map(|(point, bulge)| {
        let world = frame.point([point[0], point[1], 0.0]);
        Vertex { point: Point2 { x: world[0], y: world[1] }, bulge: *bulge }
    }).collect();
    let base = frame.origin[2] - if vector[2] < 0.0 { body.depth } else { 0.0 };
    let top_elevation = i.levels.get(storey).map_or(0.0, |level| level.top_elevation);
    let roof_type = roof_type_for(i, ifc, body.depth);
    let layers = &i.model.roof_types.get(&roof_type).ok_or("unsupported-roof-body")?.layers;
    let total: f64 = layers.iter().map(|layer| layer.thickness).sum();
    if layers.is_empty() || !layers.iter().all(|layer| layer.thickness.is_finite() && layer.thickness > 0.0) ||
        !total.is_finite() || (total - body.depth).abs() > 1e-9 * total.abs().max(body.depth.abs()).max(1.0) { return Err("unsupported-roof-body"); }
    Ok(Roof { storey: storey.to_string(), roof_type, footprint, shape: RoofShape::Flat, overhang: 0.0, base_offset: base - top_elevation, phase: phase_of(&i.doc, ifc), name: text(args, 2) })
}`;
after[0]=replace(after[0],old,fresh);
after[0]=replace(after[0],`        let Some(roof) = recorded.map(|roof| Roof { storey: storey.clone(), ..roof }).or_else(|| foreign(i, instance.id, args, &storey)) else {
            i.skip("IFCROOF", &name, "no-roof-record");
            continue;
        };`,`        let roof = match recorded {
            Some(roof) => Roof { storey: storey.clone(), ..roof },
            None => match foreign(i, instance.id, args, &storey) {
                Ok(roof) => roof,
                Err(reason) => { i.skip("IFCROOF", &name, reason); continue; }
            },
        };`);
after[1]=replace(after[1],`        let base = cx.own.elevation + roof.base_offset;`,`        let base = cx.own.top_elevation + roof.base_offset;`);
after[2]=replace(after[2],`    ("IFCOPENINGELEMENT", "opening", "Öffnung"),`,`    ("IFCOPENINGELEMENT", "opening", "Öffnung"),
    ("IFCROOF", "roof", "Dach"),`);
after[2]=replace(after[2],`    ("unsupported-opening-body",`,`    ("unsupported-roof-body", "its roof geometry, placement or layer thickness is unsupported", "die Dachgeometrie, Platzierung oder Schichtdicke wird nicht unterstützt"),
    ("unsupported-opening-body",`);
const files=[roofPath,planPath,notesPath],patch=files.map((name,n)=>createTwoFilesPatch("a/"+name,"b/"+name,before[n],after[n],"","",{context:3})).join("");
for(let n=0;n<files.length;n++)assert.equal(applyPatch(before[n],createTwoFilesPatch("a/"+files[n],"b/"+files[n],before[n],after[n],"","",{context:3})),after[n]);
const out=join(generated,"bim-ifc-roof-body-patch");await mkdir(out,{recursive:true});await writeFile(join(out,"input.patch"),patch);
const result=JSON.stringify({schema:"semio.bim.source-patch-stage/v1",baseReviewSha256,patchSha256:sha(patch),files:files.map((path,n)=>({path,pre:sha(before[n]),post:sha(after[n])}))},null,2)+"\n";
await writeFile(join(out,"patch-stage.json"),result);console.log(JSON.stringify({descriptorSha256:sha(result),patchSha256:sha(patch),files:files.map((path,n)=>({path,pre:sha(before[n]),post:sha(after[n])}))}));
