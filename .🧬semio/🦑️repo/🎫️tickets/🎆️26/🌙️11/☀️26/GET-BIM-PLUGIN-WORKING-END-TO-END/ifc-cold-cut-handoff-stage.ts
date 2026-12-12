import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated"), from=join(gen,"tb"), out=join(gen,"tk"), sha=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");
if(existsSync(out))throw Error("candidate exists");
const desc=JSON.parse(readFileSync(join(from,"patch-stage.json"),"utf8")),patch=readFileSync(join(from,"input.patch"),"utf8");
if(sha(patch)!==desc.patchSha256)throw Error("qb changed");
const before=new Map<string,Uint8Array>(desc.files.map((r:{path:string;pre:string})=>{const b=readFileSync(resolve(root,r.path));if(sha(b)!==r.pre)throw Error("preimage changed: "+r.path);return [r.path,b]}));
const {applyToolingPatchImagesV1}=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts"));
const images=applyToolingPatchImagesV1(before,patch);for(const r of desc.files)if(sha(images.get(r.path)!)!==r.post)throw Error("qb postimage changed: "+r.path);
const base="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/", editor=base+"✏️editor/🎮️commands/📤️export-model/🦀️.rs", test=base+"✏️editor/🎮️commands/📤️export-model/🧪️tests/🔬️unit/🦀️.rs", ifc=base+"🚪️io/📤️export/🏗️ifc/🦀️.rs", quantities=base+"🧬️schema/💡️inferences/🧮️quantities/🦀️.rs";
const once=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("anchor "+a.slice(0,100));return s.replace(a,b)};
const te=join(gen,"te"),td=JSON.parse(readFileSync(join(te,"patch-stage.json"),"utf8")),tp=readFileSync(join(te,"input.patch"),"utf8");
if(sha(tp)!==td.patchSha256||td.patchSha256!=="b7265d603aa780cd99ca2e8251f780aeb7b54625d8459249b03ccc638b0b2b70")throw Error("te changed");
for(const r of td.files)if(sha(before.get(r.path)!)!==r.pre)throw Error("te preimage mismatch");const ti=applyToolingPatchImagesV1(before,tp);for(const r of td.files)if(sha(ti.get(r.path)!)!==r.post)throw Error("te postimage mismatch");
let a=Buffer.from(images.get(editor)!).toString("utf8"),b=Buffer.from(images.get(test)!).toString("utf8"),c=Buffer.from(images.get(ifc)!).toString("utf8");
a=once(a,"OriginalWallNetVolume, OriginalWallShapes};","OriginalWallNetVolume, OriginalWallShapes, OriginalFlatOpeningCuts, OriginalHostCutUnion};");
a=once(a,"    cold_wall_volume: Option<OriginalWallNetVolume>,","    cold_wall_volume: Option<OriginalWallNetVolume>,\n    cold_wall_cuts: OriginalFlatOpeningCuts,\n    cold_wall_cut_union: OriginalHostCutUnion,");
a=once(a,"cold_wall_volume: None, cold_wall_prepare:","cold_wall_volume: None, cold_wall_cuts: Default::default(), cold_wall_cut_union: Default::default(), cold_wall_prepare:");
a=once(a,"        if self.cold_wall_volume.is_some() { return Ok(OriginalWallNetVolume::retirement_demand()); }","        if self.cold_wall_volume.is_some() { return Ok(OriginalWallNetVolume::retirement_demand()); }\n        if !self.cold_wall_cut_union.terminal_is_empty() { return self.cold_wall_cut_union.retirement_demands(bytes); }\n        if !self.cold_wall_cuts.terminal_is_empty() { return self.cold_wall_cuts.retirement_demands(bytes); }");
a=once(a,`                self.cold_wall_written = false;
                self.cold_wall_index += 1;`,`                if !self.cold_wall_cut_union.terminal_is_empty() {
                    let before = cx.fuel_remaining(); self.cold_wall_cut_union.close_step(read, cx).map_err(original_failure)?;
                    return Ok(if before == cx.fuel_remaining() { ArtifactCommandWorkStep::Pending { stage, preview: ENCODE_PREVIEW } } else { ArtifactCommandWorkStep::Progress { stage, preview: ENCODE_PREVIEW } });
                }
                if !self.cold_wall_cuts.terminal_is_empty() {
                    let before = cx.fuel_remaining(); self.cold_wall_cuts.close_step(read, cx).map_err(original_failure)?;
                    return Ok(if before == cx.fuel_remaining() { ArtifactCommandWorkStep::Pending { stage, preview: ENCODE_PREVIEW } } else { ArtifactCommandWorkStep::Progress { stage, preview: ENCODE_PREVIEW } });
                }
                self.cold_wall_cut_union = Default::default(); self.cold_wall_cuts = Default::default();
                self.cold_wall_written = false;
                self.cold_wall_index += 1;`);
a=once(a,`            let gross = shape.plan.ok_or_else(|| ValueError::invariant("original IFC wall plan missing"))?.area * height;
            if self.cold_wall_volume.is_none() {
                self.cold_wall_volume = OriginalWallNetVolume::new(read, revision, self.cold_wall_index, &self.cold_wall_shapes, gross, height, 0.0, cx).map_err(original_failure)?;`,`            let gross = shape.plan.ok_or_else(|| ValueError::invariant("original IFC wall plan missing"))?.area * height;
            let before = cx.fuel_remaining();
            if !self.cold_wall_cuts.step(read, revision, self.cold_wall_index, &self.cold_wall_shapes, height, cx).map_err(original_failure)? {
                let stage = "bim-export-wall-cuts"; cx.set_stage(stage);
                return Ok(if before == cx.fuel_remaining() { ArtifactCommandWorkStep::Pending { stage, preview: INFER_PREVIEW } } else { ArtifactCommandWorkStep::Progress { stage, preview: INFER_PREVIEW } });
            }
            let before = cx.fuel_remaining();
            if !self.cold_wall_cut_union.step(&self.cold_wall_cuts, read, self.cold_wall_index, cx).map_err(original_failure)? {
                let stage = "bim-export-wall-cut-union"; cx.set_stage(stage);
                return Ok(if before == cx.fuel_remaining() { ArtifactCommandWorkStep::Pending { stage, preview: INFER_PREVIEW } } else { ArtifactCommandWorkStep::Progress { stage, preview: INFER_PREVIEW } });
            }
            let area = self.cold_wall_cut_union.area(&self.cold_wall_cuts, read, self.cold_wall_index).ok_or_else(|| ValueError::invariant("original IFC wall cut area missing"))?;
            if self.cold_wall_volume.is_none() {
                self.cold_wall_volume = OriginalWallNetVolume::new(read, revision, self.cold_wall_index, &self.cold_wall_shapes, gross, height, area, cx).map_err(original_failure)?;`);
a=once(a,'writer.step_flat_wall_issued(read, &self.cold_wall_shapes, self.cold_wall_volume.as_mut().expect("wall volume cursor"), &self.original_storeys, cx)','writer.step_flat_wall_issued(read, &self.cold_wall_shapes, self.cold_wall_volume.as_mut().expect("wall volume cursor"), &self.cold_wall_cuts, &self.cold_wall_cut_union, &self.original_storeys, cx)');
const closeAnchor=`        if !self.cold_wall_shapes.terminal_is_empty() {
            let before = cx.retained_progress();`;
const closeAdd=`        if !self.cold_wall_cut_union.terminal_is_empty() {
            let before = cx.retained_progress(); let reserved_before = cx.reserved_return_progress();
            let read = self.snapshot_read.as_ref().and_then(|owner| owner.original()).ok_or_else(|| ValueError::invariant("original IFC snapshot read is retiring"))?;
            self.cold_wall_cut_union.close_step(read, cx).map_err(original_failure)?;
            return Ok(InteractiveJobCloseStep::Pending { progress: cx.fresh_retained_progress_since(before, reserved_before)? });
        }
        if !self.cold_wall_cuts.terminal_is_empty() {
            let before = cx.retained_progress(); let reserved_before = cx.reserved_return_progress();
            let read = self.snapshot_read.as_ref().and_then(|owner| owner.original()).ok_or_else(|| ValueError::invariant("original IFC snapshot read is retiring"))?;
            self.cold_wall_cuts.close_step(read, cx).map_err(original_failure)?;
            return Ok(InteractiveJobCloseStep::Pending { progress: cx.fresh_retained_progress_since(before, reserved_before)? });
        }
`;
a=once(a,closeAnchor,closeAdd+closeAnchor);
a=once(a,'self.cold_wall_volume.is_none() && self.cold_wall_shapes.terminal_is_empty()','self.cold_wall_volume.is_none() && self.cold_wall_cut_union.terminal_is_empty() && self.cold_wall_cuts.terminal_is_empty() && self.cold_wall_shapes.terminal_is_empty()');
c=once(c,'{OriginalWallNetVolume, OriginalWallShapes};','{OriginalWallNetVolume, OriginalWallShapes, OriginalFlatOpeningCuts, OriginalHostCutUnion};');
c=once(c,`        volume: &mut semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::quantities::OriginalWallNetVolume,
        levels:`,`        volume: &mut semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::quantities::OriginalWallNetVolume,
        cuts: &OriginalFlatOpeningCuts,
        union: &OriginalHostCutUnion,
        levels:`);
c=once(c,'        let Some(net_volume) = volume.step_flat_for(read, ordinal, gross, height, cx)? else { return Ok(None); };','        let opening_area = union.area(cuts, read, ordinal).ok_or_else(|| ValueError::invariant("issued IFC wall cut area unavailable"))?;\n        let Some(net_volume) = volume.step_openings_for(read, ordinal, gross, height, cuts, union, cx)? else { return Ok(None); };');
c=once(c,'gross_side_area: side, net_side_area: side.max(0.0), gross_volume: gross','gross_side_area: side, opening_area, net_side_area: (side - opening_area).max(0.0), gross_volume: gross');
b=once(b,'[None, Some("bim-export-wall-shapes"), Some("bim-export-wall-volume")]','[None, Some("bim-export-wall-shapes"), Some("bim-export-wall-cuts"), Some("bim-export-wall-cut-union"), Some("bim-export-wall-volume")]');
const modified=new Map([[editor,a],[test,b],[ifc,c],[quantities,Buffer.from(ti.get(quantities)!).toString("utf8")]]);
const section=(p:string,old:string,next:string)=>{if(!old.endsWith("\n")||!next.endsWith("\n")||old.includes("\r")||next.includes("\r"))throw Error("line endings");const x=old.slice(0,-1).split("\n"),y=next.slice(0,-1).split("\n");return `diff --git a/${p} b/${p}\n--- a/${p}\n+++ b/${p}\n@@ -1,${x.length} +1,${y.length} @@\n`+x.map(t=>"-"+t+"\n").join("")+y.map(t=>"+"+t+"\n").join("")};
let count=0;const result=patch.split(/(?=^diff --git )/mu).filter(Boolean).map((part:string)=>{for(const [p,next] of modified)if(part.startsWith(`diff --git a/${p} b/${p}\n`)){count++;return section(p,Buffer.from(before.get(p)!).toString("utf8"),next)}return part}).join("");
if(count!==modified.size)throw Error("section count");
const checked=applyToolingPatchImagesV1(before,result),files=desc.files.map((r:{path:string;pre:string;post:string})=>({...r,post:sha(checked.get(r.path)!)}));
for(const r of files)if(!modified.has(r.path)&&r.post!==desc.files.find((x:{path:string})=>x.path===r.path).post)throw Error("unrelated image changed");
for(const input of desc.inputs??[])if(sha(readFileSync(resolve(root,input.path)))!==input.sha256)throw Error("input changed");
mkdirSync(out);writeFileSync(join(out,"input.patch"),result);writeFileSync(join(out,"patch-stage.json"),JSON.stringify({...desc,patchSha256:sha(result),files},null,2)+"\n");
console.log(JSON.stringify({patchSha256:sha(result),files:files.length,changes:files.filter((r:{path:string})=>modified.has(r.path)),verified:true}));
