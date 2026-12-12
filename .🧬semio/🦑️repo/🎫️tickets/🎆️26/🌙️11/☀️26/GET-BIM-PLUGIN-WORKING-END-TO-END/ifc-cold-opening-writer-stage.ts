import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated"), from=join(gen,"tk"), out=join(gen,"tm"), sha=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");
if(existsSync(out))throw Error("candidate exists");
const desc=JSON.parse(readFileSync(join(from,"patch-stage.json"),"utf8")),patch=readFileSync(join(from,"input.patch"),"utf8");
if(sha(patch)!==desc.patchSha256)throw Error("qb changed");
const before=new Map<string,Uint8Array>(desc.files.map((r:{path:string;pre:string})=>{const b=readFileSync(resolve(root,r.path));if(sha(b)!==r.pre)throw Error("preimage changed: "+r.path);return [r.path,b]}));
const {applyToolingPatchImagesV1}=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts"));
const images=applyToolingPatchImagesV1(before,patch);for(const r of desc.files)if(sha(images.get(r.path)!)!==r.post)throw Error("qb postimage changed: "+r.path);
const base="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/", editor=base+"✏️editor/🎮️commands/📤️export-model/🦀️.rs", ifc=base+"🚪️io/📤️export/🏗️ifc/🦀️.rs";
const once=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("anchor "+a.slice(0,100));return s.replace(a,b)};
let a=Buffer.from(images.get(editor)!).toString("utf8"),c=Buffer.from(images.get(ifc)!).toString("utf8");
a=once(a,'    wall_host: Option<u64>,','    wall_host: Option<u64>,\n    wall_host_ordinal: Option<usize>,');
a=once(a,'wall_host: None, wall_search_lower:','wall_host: None, wall_host_ordinal: None, wall_search_lower:');
a=once(a,'                self.wall_host = *self.wall_placements.get(middle).ok_or_else(|| ValueError::invariant("wall placement has not been published"))?;','                self.wall_host = *self.wall_placements.get(middle).ok_or_else(|| ValueError::invariant("wall placement has not been published"))?;\n                self.wall_host_ordinal = Some(middle);');
a=once(a,`    ) -> Result<ArtifactCommandWorkStep<EditorApp<BimModelApp>>, OriginalTurnFailure> {
        let read = self.snapshot_read.as_ref().and_then(|owner| owner.original())`,`    ) -> Result<ArtifactCommandWorkStep<EditorApp<BimModelApp>>, OriginalTurnFailure> {
        if self.wall_emitted && !self.prepare_wall_turn(snapshot, cx)? {
            let stage = "bim-export-wall-placements"; cx.set_stage(stage);
            return Ok(ArtifactCommandWorkStep::Progress { stage, preview: ENCODE_PREVIEW });
        }
        let read = self.snapshot_read.as_ref().and_then(|owner| owner.original())`);
a=once(a,`            if self.cold_wall_index == snapshot.walls.len() {
                writer.finish_flat_walls_issued(read).map_err(|error| failed(format, error))?;
                return Ok(ArtifactCommandWorkStep::Progress { stage, preview: ENCODE_PREVIEW });
            }`,`            if self.cold_wall_index == snapshot.walls.len() {
                if !self.wall_emitted {
                    if !cx.charge_retained_item(std::mem::size_of::<bool>(), 0, 0)? { return Ok(ArtifactCommandWorkStep::Pending { stage, preview: ENCODE_PREVIEW }); }
                    self.wall_emitted = true;
                    return Ok(ArtifactCommandWorkStep::Progress { stage, preview: ENCODE_PREVIEW });
                }
                let before = cx.fuel_remaining();
                let complete = writer.step_flat_opening_issued(read, &self.cold_wall_shapes, &self.original_storeys, self.wall_host_ordinal, self.wall_host, cx).map_err(original_failure)?;
                if before == cx.fuel_remaining() { return Ok(ArtifactCommandWorkStep::Pending { stage, preview: ENCODE_PREVIEW }); }
                self.wall_host = None; self.wall_host_ordinal = None; self.wall_host_ready = false;
                self.wall_search_lower = 0; self.wall_search_upper = None; self.wall_search_byte = 0;
                if complete { self.wall_emitted = false; }
                return Ok(ArtifactCommandWorkStep::Progress { stage, preview: ENCODE_PREVIEW });
            }`);
const anchor='    /// 🎟️ Advances one ordinary stage against the exact issued read.';
const method=`    /// 🪟️ Writes one authored flat-host opening against the issuing snapshot.
    pub fn step_flat_opening_issued(
        &mut self,
        read: &semio_os_kernel::os_store::snapshot_read::SnapshotRead<ModelSnapshot>,
        shapes: &OriginalWallShapes,
        levels: &semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::original_storeys::OriginalStoreyLevels,
        host: Option<usize>, placement: Option<u64>, cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<bool, semio_os_kernel::InferenceWorkFailure> {
        use semio_framework_value::ValueError;
        use semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::quantities::ElementQuantity;
        use semio_s_artifact_bim_model_tests_5::standards::v1::subsets::any::io::export::ifc::walls::{opening_from_plan, OpeningFrameData};
        let model = self.issued_model(read).map_err(|_| ValueError::invariant("issued IFC opening source changed"))?;
        if self.stage() != Some("walls") || !self.split_walls || self.next_wall != model.walls.len() || self.staged.as_ref().is_none_or(|staged| staged.ifc.schema != Schema::Ifc2x3) {
            return Err(ValueError::invariant("issued IFC opening turn is out of order").into());
        }
        if !cx.charge_work_unit() { return Ok(false); }
        let Some((id, opening)) = model.openings.get_index(self.next_opening) else { self.split_walls = false; self.next += 1; return Ok(true); };
        let facts = if let Some(ordinal) = host {
            let (wall_id, wall) = model.walls.get_index(ordinal).ok_or_else(|| ValueError::invariant("issued IFC opening host missing"))?;
            if wall_id != &opening.host || placement.is_none() { return Err(ValueError::invariant("issued IFC opening host placement changed").into()); }
            let shape = shapes.get(read, ordinal).flatten().ok_or_else(|| ValueError::invariant("issued IFC opening host shape missing"))?;
            let own = levels.get(read, &wall.storey).ok_or_else(|| ValueError::invariant("issued IFC opening storey missing"))?;
            let target = match &wall.top { semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::TopConstraint::Storey { storey, .. } => levels.get(read, storey), _ => None };
            let (base, _) = semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::quantities::vertical_of(wall.base_offset, &wall.top, &own, target.as_ref());
            let size = semio_s_artifact_bim_model_authored::standards::v1::subsets::any::schema::authored::sizes::resolve_size(model, opening);
            let (face_front, face_back) = if opening.flip_facing { (shape.offset_right, shape.offset_left) } else { (shape.offset_left, shape.offset_right) };
            let frame = OpeningFrameData { origin_z: base + size.sill, setback: opening.reveal_depth.map(|depth| depth.clamp(0.0, shape.thickness)), face_front, face_back };
            let quantity = ElementQuantity { width: size.width, height: size.height, gross_area: size.width * size.height, ..Default::default() };
            Some((shape, base, frame, quantity))
        } else {
            if placement.is_some() { return Err(ValueError::invariant("issued IFC opening placement lacks host").into()); }
            None
        };
        let staged = self.staged.take().ok_or_else(|| ValueError::invariant("issued IFC writer retired"))?;
        let empty = ModelInference::default(); let mut export = Export::resume(model, &empty, staged);
        let result = if let Some((shape, base, frame, quantity)) = facts {
            opening_from_plan(&mut export, id, opening, placement, &shape, base, Some(frame), Some(&quantity))
        } else { export.skip("opening", id, "its host is not a written wall"); Ok(()) };
        self.staged = Some(export.suspend()); result.map_err(ValueError::invariant)?;
        self.next_opening += 1; Ok(false)
    }

`;
c=once(c,anchor,method+anchor);
const modified=new Map([[editor,a],[ifc,c]]);
const section=(p:string,old:string,next:string)=>{if(!old.endsWith("\n")||!next.endsWith("\n")||old.includes("\r")||next.includes("\r"))throw Error("line endings");const x=old.slice(0,-1).split("\n"),y=next.slice(0,-1).split("\n");return `diff --git a/${p} b/${p}\n--- a/${p}\n+++ b/${p}\n@@ -1,${x.length} +1,${y.length} @@\n`+x.map(t=>"-"+t+"\n").join("")+y.map(t=>"+"+t+"\n").join("")};
let count=0;const result=patch.split(/(?=^diff --git )/mu).filter(Boolean).map((part:string)=>{for(const [p,next] of modified)if(part.startsWith(`diff --git a/${p} b/${p}\n`)){count++;return section(p,Buffer.from(before.get(p)!).toString("utf8"),next)}return part}).join("");
if(count!==modified.size)throw Error("section count");
const checked=applyToolingPatchImagesV1(before,result),files=desc.files.map((r:{path:string;pre:string;post:string})=>({...r,post:sha(checked.get(r.path)!)}));
for(const r of files)if(!modified.has(r.path)&&r.post!==desc.files.find((x:{path:string})=>x.path===r.path).post)throw Error("unrelated image changed");
for(const input of desc.inputs??[])if(sha(readFileSync(resolve(root,input.path)))!==input.sha256)throw Error("input changed");
mkdirSync(out);writeFileSync(join(out,"input.patch"),result);writeFileSync(join(out,"patch-stage.json"),JSON.stringify({...desc,patchSha256:sha(result),files},null,2)+"\n");
console.log(JSON.stringify({patchSha256:sha(result),files:files.length,changes:files.filter((r:{path:string})=>modified.has(r.path)),verified:true}));
