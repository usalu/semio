
import {readFileSync,writeFileSync,mkdirSync,existsSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {join,resolve} from 'node:path';
const root=process.cwd(), gen=join(import.meta.dir,'🗑️generated'), src=join(gen,'sp'), dst=join(gen,'zu');if(existsSync(dst))throw Error('zs exists');
const sha=(x:Uint8Array|string)=>createHash('sha256').update(x).digest('hex');
const desc=JSON.parse(readFileSync(join(src,'patch-stage.json'),'utf8')),patch=readFileSync(join(src,'input.patch'),'utf8');if(sha(patch)!==desc.patchSha256)throw Error('base patch changed');
const {applyToolingPatchImagesV1}=await import(resolve(root,'🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts'));
const before=new Map<string,Uint8Array>(desc.files.map((x:any)=>{let b=readFileSync(x.path);if(sha(b)!==x.pre)throw Error('preimage changed '+x.path);return [x.path,b]}));const after=applyToolingPatchImagesV1(before,patch);for(const x of desc.files)if(sha(after.get(x.path)!)!==x.post)throw Error('postimage changed '+x.path);
const find=(suffix:string)=>{const k=[...after.keys()].find(x=>x.endsWith(suffix));if(!k)throw Error('missing '+suffix);return k};const writer=find('🏗️ifc/🦀️.rs'),editor=find('🎮️commands/📤️export-model/🦀️.rs');let t=Buffer.from(after.get(writer)!).toString();
const rep=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error('anchor: '+a);return s.replace(a,b)};
t=rep(t,'use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::ifc::writer::Schema;', 'use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::ifc::writer::Schema;\npub use semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::quantities::{OriginalWallNetVolume, OriginalWallShapes};');
t=rep(t,'    /// 🎟️ Advances one ordinary stage against the exact issued read.',readFileSync(join(import.meta.dir,'ifc-cold-wall-writer-bridge.rs.in'),'utf8')+'\n    /// 🎟️ Advances one ordinary stage against the exact issued read.');after.set(writer,Buffer.from(t));
let e=Buffer.from(after.get(editor)!).toString();e=rep(e,'use semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::{IfcExportArtifact, StagedExport, can_emit_cold_column};','use semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::{IfcExportArtifact, StagedExport, can_emit_cold_column, OriginalWallNetVolume, OriginalWallShapes};\nuse semio_s_artifact_bim_model_storey_levels::standards::v1::subsets::any::schema::inferences::storey_levels::vertical_of;\nuse semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::TopConstraint;');
e=rep(e,'    original_storeys: OriginalStoreyLevels,\n',`    original_storeys: OriginalStoreyLevels,
    cold_wall_shapes: OriginalWallShapes,
    cold_wall_volume: Option<OriginalWallNetVolume>,
    cold_wall_prepare: usize,
    cold_wall_index: usize,
    cold_wall_written: bool,
    cold_wall_refusal: Option<&'static str>,
`);
e=rep(e,'original_storeys: Default::default(), wall_placements:', 'original_storeys: Default::default(), cold_wall_shapes: Default::default(), cold_wall_volume: None, cold_wall_prepare: 0, cold_wall_index: 0, cold_wall_written: false, cold_wall_refusal: None, wall_placements:');
e=rep(e,'        if self.wall_pending.is_some() { return Ok(RetirementDemand',`        if self.cold_wall_volume.is_some() { return Ok(OriginalWallNetVolume::retirement_demand()); }
        if !self.cold_wall_shapes.terminal_is_empty() { return self.cold_wall_shapes.retirement_demands(bytes); }
        if self.wall_pending.is_some() { return Ok(RetirementDemand`);
e=rep(e,'        let stage = self.writer.as_ref().and_then(|writer| writer.original()).and_then(StagedExport::stage).unwrap_or("library");', readFileSync(join(import.meta.dir,'ifc-cold-wall-preflight.rs.in'),'utf8')+'\n        let stage = self.writer.as_ref().and_then(|writer| writer.original()).and_then(StagedExport::stage).unwrap_or("library");');
e=rep(e,'        if let Some(artifact) = writer.step_from_levels_issued(read, |id| self.original_storeys.get(read, id)) {',readFileSync(join(import.meta.dir,'ifc-cold-wall-emission.rs.in'),'utf8')+'\n        if let Some(artifact) = writer.step_from_levels_issued(read, |id| self.original_storeys.get(read, id)) {');
e=rep(e,'        if self.wall_pending.is_some() {\n            let before = cx.retained_progress();',`        if self.cold_wall_volume.is_some() {
            let before = cx.retained_progress();
            let reserved_before = cx.reserved_return_progress();
            let read = self.snapshot_read.as_ref().and_then(|owner| owner.original()).ok_or_else(|| ValueError::invariant("original IFC snapshot read is retiring"))?;
            OriginalWallNetVolume::close_slot(&mut self.cold_wall_volume, read, cx).map_err(original_failure)?;
            return Ok(InteractiveJobCloseStep::Pending { progress: cx.fresh_retained_progress_since(before, reserved_before)? });
        }
        if !self.cold_wall_shapes.terminal_is_empty() {
            let before = cx.retained_progress();
            let reserved_before = cx.reserved_return_progress();
            self.cold_wall_shapes.close_step(cx).map_err(original_failure)?;
            return Ok(InteractiveJobCloseStep::Pending { progress: cx.fresh_retained_progress_since(before, reserved_before)? });
        }
        if self.wall_pending.is_some() {
            let before = cx.retained_progress();`);
e=rep(e,'self.access.terminal_is_empty() && self.wall_pending.is_none()', 'self.access.terminal_is_empty() && self.cold_wall_volume.is_none() && self.cold_wall_shapes.terminal_is_empty() && self.wall_pending.is_none()');
e=rep(e,"fn cold_ifc_refusal(model: &ModelSnapshot) -> Option<&'static str> {",`fn cold_ifc_refusal(model: &ModelSnapshot, allow_walls: bool) -> Option<&'static str> {
    if !allow_walls && !model.walls.is_empty() { return Some("IFC export needs a completed render for walls."); }`);
e=rep(e,'        walls => "walls", wall_sweeps => "wall sweeps",','        wall_sweeps => "wall sweeps",');
e=rep(e,'schema.and_then(|_| cold_ifc_refusal(snapshot)).or(self.cold_column_refusal)', 'schema.and_then(|_| cold_ifc_refusal(snapshot, format == "ifc2x3")).or(self.cold_column_refusal).or(self.cold_wall_refusal)');after.set(editor,Buffer.from(e));
const rows=[...before.keys()].sort().map(path=>({path,pre:sha(before.get(path)!),post:sha(after.get(path)!)}));const combined=rows.map(({path})=>{const a=Buffer.from(before.get(path)!).toString(),b=Buffer.from(after.get(path)!).toString();if(!a.endsWith('\n')||!b.endsWith('\n'))throw Error('line endings');const aa=a.slice(0,-1).split('\n'),bb=b.slice(0,-1).split('\n');return ['diff --git a/'+path+' b/'+path,'--- a/'+path,'+++ b/'+path,'@@ -1,'+aa.length+' +1,'+bb.length+' @@',...aa.map(x=>'-'+x),...bb.map(x=>'+'+x),''].join('\n')}).join('');const checked=applyToolingPatchImagesV1(before,combined);for(const row of rows)if(sha(checked.get(row.path)!)!==row.post)throw Error('postimage');for(const x of desc.inputs??[])if(sha(readFileSync(x.path))!==x.sha256)throw Error('input');mkdirSync(dst);writeFileSync(join(dst,'input.patch'),combined,{flag:'wx'});writeFileSync(join(dst,'patch-stage.json'),JSON.stringify({...desc,patchSha256:sha(combined),files:rows},null,2)+'\n',{flag:'wx'});console.log(JSON.stringify({patch:sha(combined),rows:rows.length,changed:rows.filter(x=>x.path===writer||x.path===editor)}));
