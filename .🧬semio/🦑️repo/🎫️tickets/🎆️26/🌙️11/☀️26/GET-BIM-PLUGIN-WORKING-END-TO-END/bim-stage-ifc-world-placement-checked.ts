import assert from "node:assert/strict";
import { readFile,mkdir,writeFile } from "node:fs/promises";
import { join } from "node:path";
const generated=join(import.meta.dirname,"🗑️generated"),guard=join(generated,"bim-ifc-column-reader-guard-stage"),types=join(generated,"bim-ifc-slab-type-stage"),sha=(b:Uint8Array|string)=>Bun.SHA256.hash(b,"hex");
const g=await readFile(join(guard,"review.json")),t=await readFile(join(types,"review.json"));
const readerParentReviewSha256="59ed9ce01a54e7e982a076a67d96b89719b98ba13cae56797bf2920a7f257e33",baseReviewSha256="c6dd86697b6dae9e3cf235c06451c5561811d19a86b82d6df8688eb0a0c364bd";
assert.equal(sha(g),readerParentReviewSha256);assert.equal(sha(t),baseReviewSha256);
const reader=JSON.parse(g.toString()).changes.find((r:any)=>r.path.endsWith("📖️reader/🦀️.rs"));
const typed=JSON.parse(t.toString()).changes, elements=typed.find((r:any)=>r.path.endsWith("🏗️elements/🦀️.rs")), notes=typed.find((r:any)=>r.path.endsWith("🗒️notes/🦀️.rs"));
assert.equal(reader.after,"91bc351c49db7877c7e3c7a12e2c69855ec220efa52aaa306ff67ba6a7e6a0b1");
assert.equal(elements.after,"97086abc0d4acb83bfadff0aaa7ab06bf153b07cfb45b06b7444f4d9dfb1d8f2");
assert.equal(notes.after,"091ed14eb45444578850e1d41659bcfef456232e187c1b52ae0595b0b6be2c3d");
const rec=await readFile(join(generated,"bim-candidate-source-1625.json"));assert.equal(sha(rec),"94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01");const nativeRoot=JSON.parse(rec.toString()).root;
const base="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🏗️ifc/";
const files=[
{path:reader.path,before:reader.after,from:join(guard,reader.after)},
{path:elements.path,before:elements.after,from:join(types,elements.after)},
{path:notes.path,before:notes.after,from:join(types,notes.after)},
{path:base+"🦀️.rs",before:"385f0e41cb0ee03e9767dcb5b0270e536d4f3adc1e2bf5885cc838f0a193a6a6",from:join(nativeRoot,base+"🦀️.rs")},
{path:base+"🏛️spatial/🦀️.rs",before:"a13a864b26b2b2d1043a98ca5eb4a5e89103c240bf2b615cc7e17e84b443a5bc",from:join(nativeRoot,base+"🏛️spatial/🦀️.rs")}
];
const texts=await Promise.all(files.map(async f=>{const b=await readFile(f.from);assert.equal(sha(b),f.before);return b.toString()}));
const replace=(s:string,a:string,b:string)=>{assert.equal(s.split(a).length,2,"unique source anchor: "+a.slice(0,100));return s.replace(a,b)};
texts[0]=replace(texts[0],`    /// 🌍️ The world placement of an \`IfcLocalPlacement\` chain.
    pub fn world(&self, value: &Part21Value) -> Rigid {
        match self.follow_args(value, "IFCLOCALPLACEMENT") {
            Some(args) => {
                let (Some(parent), Some(placement)) = (args.first(), args.get(1)) else { return Rigid::IDENTITY };
                let relative = self.axis_placement(placement);
                if parent.is_unset() {
                    relative
                } else {
                    relative.transformed_by(&self.world(parent))
                }
            }
            None => Rigid::IDENTITY,
        }
    }`,`    /// 🌍️ Returns the world frame and whether every referenced placement was valid.
    pub fn world_status(&self, value: &Part21Value) -> (Rigid, bool) {
        if value.is_unset() { return (Rigid::IDENTITY, true); }
        let mut current = value;
        let mut result = Rigid::IDENTITY;
        let mut valid = true;
        let mut remaining = self.document.instances.len();
        let mut checkpoint = value.as_ref_id();
        let mut power = 1usize;
        let mut span = 0usize;
        loop {
            let Some(args) = self.follow_args(current, "IFCLOCALPLACEMENT") else { return (result, false) };
            if remaining == 0 { return (Rigid::IDENTITY, false); }
            remaining -= 1;
            let (Some(parent), Some(placement)) = (args.first(), args.get(1)) else { return (result, false) };
            let checked = if placement.is_unset() { None } else { self.checked_axis_placement(placement) };
            let relative = match checked {
                Some(frame) => frame,
                None => { valid = false; self.axis_placement(placement) }
            };
            result = result.transformed_by(&relative);
            if parent.is_unset() { return (result, valid); }
            let Some(next) = parent.as_ref_id() else { return (result, false) };
            span += 1;
            if checkpoint == Some(next) { return (Rigid::IDENTITY, false); }
            if span == power {
                checkpoint = Some(next);
                power = power.saturating_mul(2);
                span = 0;
            }
            current = parent;
        }
    }

    /// 🌍️ The world placement of an \`IfcLocalPlacement\` chain, with the existing identity fallback for cycles.
    pub fn world(&self, value: &Part21Value) -> Rigid {
        self.world_status(value).0
    }

    /// ✅️ The world frame only when all referenced placement records are valid.
    pub fn checked_world(&self, value: &Part21Value) -> Option<Rigid> {
        let (world, valid) = self.world_status(value);
        valid.then_some(world)
    }`);
const old=`    let to_building = i.in_building(&args[5], &storey);`;
const slabStart=texts[1].indexOf("fn slab(i:"),columnStart=texts[1].indexOf("fn column(i:"),beamStart=texts[1].indexOf("fn beam(i:");
assert.ok(slabStart>=0&&columnStart>slabStart&&beamStart>columnStart);
let slab=texts[1].slice(slabStart,columnStart),column=texts[1].slice(columnStart,beamStart);
slab=replace(slab,old,`    let Some(to_building) = args.get(5).and_then(|placement| i.checked_in_building(placement, &storey)) else {
        i.skip("IFCSLAB", &label_text, "invalid-ifc-placement");
        return;
    };`);
column=replace(column,old,`    let Some(to_building) = args.get(5).and_then(|placement| i.checked_in_building(placement, &storey)) else {
        i.skip("IFCCOLUMN", &label_text, "invalid-ifc-placement");
        return;
    };`);
texts[1]=texts[1].slice(0,slabStart)+slab+column+texts[1].slice(beamStart);
texts[2]=replace(texts[2],`    ("unsupported-slab-frame",`,`    ("invalid-ifc-placement", "its IFC placement chain is invalid or cyclic", "die IFC-Platzierungskette ist ungültig oder zyklisch"),
    ("unsupported-slab-frame",`);
texts[3]=replace(texts[3],`use std::collections::BTreeMap;`,`use std::collections::{BTreeMap, BTreeSet};`);
texts[3]=replace(texts[3],`    pub building_world: BTreeMap<String, Rigid>,`,`    pub building_world: BTreeMap<String, Rigid>,
    pub invalid_site_world: BTreeSet<String>,
    pub invalid_building_world: BTreeSet<String>,`);
texts[3]=replace(texts[3],`site_world: BTreeMap::new(), building_world: BTreeMap::new(), storey_ids:`,`site_world: BTreeMap::new(), building_world: BTreeMap::new(), invalid_site_world: BTreeSet::new(), invalid_building_world: BTreeSet::new(), storey_ids:`);
const method=`    /// 🧩️ Marks every part below \`whole\` (nested aggregation included) as imported with it: `;
const methodAnchor=`    /// 🧩️ Marks every part below \`whole\` (nested aggregation included) as imported with it, so the unsupported-class note leaves them out.`;
texts[3]=replace(texts[3],methodAnchor,`    /// ✅️ The checked product placement in a building whose imported frame is valid.
    pub fn checked_in_building(&self, placement: &Part21Value, storey: &str) -> Option<Rigid> {
        let building_id = self.model.storeys.get(storey).map(|row| row.building.as_str());
        if building_id.is_some_and(|id| self.invalid_building_world.contains(id)) { return None; }
        let world = self.doc.checked_world(placement)?;
        let building = building_id.and_then(|id| self.building_world.get(id));
        Some(building.map_or(world, |building| world.relative_to(building)))
    }

`+methodAnchor);
texts[4]=replace(texts[4],`        i.site_world.insert(id.clone(), i.doc.world(&args[5]));`,`        let (world, valid) = i.doc.world_status(&args[5]);
        if !valid { i.invalid_site_world.insert(id.clone()); }
        i.site_world.insert(id.clone(), world);`);
texts[4]=replace(texts[4],`        let world = i.doc.world(&args[5]);
        let relative = world.relative_to(i.site_world.get(&site).unwrap_or(&semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::import::ifc::frames::Rigid::IDENTITY));`,`        let (world, valid) = i.doc.world_status(&args[5]);
        if !valid || i.invalid_site_world.contains(&site) { i.invalid_building_world.insert(id.clone()); }
        let relative = world.relative_to(i.site_world.get(&site).unwrap_or(&semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::import::ifc::frames::Rigid::IDENTITY));`);
texts[4]=replace(texts[4],`        let world = i.site_world.get(&first_site).copied().unwrap_or(semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::import::ifc::frames::Rigid::IDENTITY);
        i.model.buildings.cold_insert("bldg-1".into(),`,`        let world = i.site_world.get(&first_site).copied().unwrap_or(semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::import::ifc::frames::Rigid::IDENTITY);
        if i.invalid_site_world.contains(&first_site) { i.invalid_building_world.insert("bldg-1".into()); }
        i.model.buildings.cold_insert("bldg-1".into(),`);
const out=join(generated,"bim-ifc-world-placement-stage");await mkdir(out,{recursive:true});const rows=[];
for(let n=0;n<files.length;n++){const after=sha(texts[n]);await writeFile(join(out,after),texts[n]);rows.push({path:files[n].path,before:files[n].before,after,source:"object",stage:"guest"});}
const review=JSON.stringify({schema:"semio.bim.source-layer-review/v1",baseReviewSha256,readerParentReviewSha256,changes:rows},null,2)+"\n";
await writeFile(join(out,"review.json"),review);console.log(JSON.stringify({reviewSha256:sha(review),changes:rows}));
