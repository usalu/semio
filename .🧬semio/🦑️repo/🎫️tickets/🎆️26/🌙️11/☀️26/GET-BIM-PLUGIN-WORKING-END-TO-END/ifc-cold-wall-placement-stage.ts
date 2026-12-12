import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated"), from=join(gen,"sq"), out=join(gen,"tb"), sha=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");
if(existsSync(out))throw Error("candidate exists");
const desc=JSON.parse(readFileSync(join(from,"patch-stage.json"),"utf8")),patch=readFileSync(join(from,"input.patch"),"utf8");
if(sha(patch)!==desc.patchSha256)throw Error("sq changed");
const before=new Map<string,Uint8Array>(desc.files.map((r:{path:string;pre:string})=>{const b=readFileSync(resolve(root,r.path));if(sha(b)!==r.pre)throw Error("preimage changed: "+r.path);return [r.path,b]}));
const {applyToolingPatchImagesV1}=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts"));
const images=applyToolingPatchImagesV1(before,patch);for(const r of desc.files)if(sha(images.get(r.path)!)!==r.post)throw Error("sq postimage changed: "+r.path);
const base="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/", editor=base+"✏️editor/🎮️commands/📤️export-model/🦀️.rs", test=base+"✏️editor/🎮️commands/📤️export-model/🧪️tests/🔬️unit/🦀️.rs", frames=base+"🧬️schema/💡️inferences/🪟️opening-frames/🦀️.rs", framesTest=base+"🧬️schema/💡️inferences/🪟️opening-frames/🧪️tests/🔬️unit/🦀️.rs";
const once=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("anchor "+a.slice(0,120));return s.replace(a,b)};
const sv=join(gen,"sv"),vd=JSON.parse(readFileSync(join(sv,"patch-stage.json"),"utf8")),vp=readFileSync(join(sv,"input.patch"),"utf8");
if(sha(vp)!==vd.patchSha256||vd.patchSha256!=="8aaecf9c139b4ae6a6d600a1c981a82cb642ccc57bf1634985f50487387070d4")throw Error("sv changed");
for(const r of vd.files)if(sha(before.get(r.path)!)!==r.pre)throw Error("sv preimage mismatch");
const vi=applyToolingPatchImagesV1(before,vp);for(const r of vd.files)if(sha(vi.get(r.path)!)!==r.post)throw Error("sv postimage mismatch");
let a=Buffer.from(images.get(editor)!).toString("utf8"),b=Buffer.from(images.get(test)!).toString("utf8");
a=once(a,`    fn close_demand(&self, bytes: usize) -> Result<RetirementDemand, ValueError> {`,`    /// 🧪️ Counts issued wall placements retained by the mounted export.
    #[cfg(any(test, feature = "testkit"))]
    pub fn test_issued_wall_placement_count(&self) -> usize { self.wall_placements.iter().filter(|(_, placement)| placement.is_some()).count() }

    fn close_demand(&self, bytes: usize) -> Result<RetirementDemand, ValueError> {`);
a=once(a,`        if self.writer.is_none() {
            self.writer = Some(ControlledRetirement::retain(StagedExport::new_issued(schema, read).map_err(|error| failed(format, error))?));
        }
        let writer = self.writer.as_mut().expect("issued IFC writer");`,`        if self.writer.is_none() {
            self.writer = Some(ControlledRetirement::retain(StagedExport::new_issued(schema, read).map_err(|error| failed(format, error))?));
        }
        if stage == "walls" && !snapshot.walls.is_empty() {
            let placement_stage = "bim-export-wall-placements";
            cx.set_stage(placement_stage);
            let before = cx.fuel_remaining();
            if !self.wall_placements.admit_source_step(cx).map_err(original_failure)? || !self.wall_placements.initialize_step(snapshot.walls.len(), cx).map_err(original_failure)? {
                return Ok(if before == cx.fuel_remaining() { ArtifactCommandWorkStep::Pending { stage: placement_stage, preview: ENCODE_PREVIEW } } else { ArtifactCommandWorkStep::Progress { stage: placement_stage, preview: ENCODE_PREVIEW } });
            }
            if self.wall_pending.is_some() {
                self.wall_placements.publish_step(self.wall_pending_ordinal, &mut self.wall_pending, cx).map_err(original_failure)?;
                return Ok(if before == cx.fuel_remaining() { ArtifactCommandWorkStep::Pending { stage: placement_stage, preview: ENCODE_PREVIEW } } else { ArtifactCommandWorkStep::Progress { stage: placement_stage, preview: ENCODE_PREVIEW } });
            }
        }
        let writer = self.writer.as_mut().expect("issued IFC writer");`);
a=once(a,`            let before = cx.fuel_remaining();
            if writer.step_flat_wall_issued(read, &self.cold_wall_shapes, self.cold_wall_volume.as_mut().expect("wall volume cursor"), &self.original_storeys, cx).map_err(original_failure)?.is_some() {
                self.cold_wall_written = true;
            }`,`            let before = cx.fuel_remaining();
            if !cx.charge_retained_item(std::mem::size_of::<Option<Option<u64>>>(), 0, 0)? { return Ok(ArtifactCommandWorkStep::Pending { stage, preview: ENCODE_PREVIEW }); }
            if let Some((ordinal, placement)) = writer.step_flat_wall_issued(read, &self.cold_wall_shapes, self.cold_wall_volume.as_mut().expect("wall volume cursor"), &self.original_storeys, cx).map_err(original_failure)? {
                if ordinal != self.cold_wall_index { return Err(ValueError::invariant("issued IFC wall placement ordinal changed").into()); }
                self.wall_pending_ordinal = ordinal;
                self.wall_pending = Some(Some(placement));
                self.cold_wall_written = true;
            }`);
b=once(b,`            assert!(reached_volume, "cold export advances source-funded wall quantities");`,`            assert!(reached_volume, "cold export advances source-funded wall quantities");
            assert_eq!(work.test_issued_wall_placement_count(), snapshot.walls.len(), "every emitted flat wall publishes its actual placement before completion");`);
const modified=new Map([[editor,a],[test,b],[frames,Buffer.from(vi.get(frames)!).toString("utf8")],[framesTest,Buffer.from(vi.get(framesTest)!).toString("utf8")]]);
const section=(p:string,old:string,next:string)=>{if(!old.endsWith("\n")||!next.endsWith("\n")||old.includes("\r")||next.includes("\r"))throw Error("line endings");const x=old.slice(0,-1).split("\n"),y=next.slice(0,-1).split("\n");return `diff --git a/${p} b/${p}\n--- a/${p}\n+++ b/${p}\n@@ -1,${x.length} +1,${y.length} @@\n`+x.map(t=>"-"+t+"\n").join("")+y.map(t=>"+"+t+"\n").join("")};
let count=0;const result=patch.split(/(?=^diff --git )/mu).filter(Boolean).map((part:string)=>{for(const [p,next] of modified)if(part.startsWith(`diff --git a/${p} b/${p}\n`)){count++;return section(p,Buffer.from(before.get(p)!).toString("utf8"),next)}return part}).join("");
if(count!==modified.size)throw Error("section count");
const checked=applyToolingPatchImagesV1(before,result),files=desc.files.map((r:{path:string;pre:string;post:string})=>({...r,post:sha(checked.get(r.path)!)}));
for(const r of files)if(!modified.has(r.path)&&r.post!==desc.files.find((x:{path:string})=>x.path===r.path).post)throw Error("unrelated image changed");
for(const input of desc.inputs??[])if(sha(readFileSync(resolve(root,input.path)))!==input.sha256)throw Error("input changed");
mkdirSync(out);writeFileSync(join(out,"input.patch"),result);writeFileSync(join(out,"patch-stage.json"),JSON.stringify({...desc,patchSha256:sha(result),files},null,2)+"\n");
console.log(JSON.stringify({patchSha256:sha(result),files:files.length,changes:files.filter((r:{path:string})=>modified.has(r.path)),verified:true}));
