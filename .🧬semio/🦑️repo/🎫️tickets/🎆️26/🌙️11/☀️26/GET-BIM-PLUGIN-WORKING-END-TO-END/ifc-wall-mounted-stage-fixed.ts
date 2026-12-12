
import {readFileSync,writeFileSync,mkdirSync,existsSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {join,resolve} from 'node:path';
const root=process.cwd(), gen=join(import.meta.dir,'🗑️generated'), src=join(gen,'zg'), dst=join(gen,'zi');if(existsSync(dst))throw Error('zh exists');
const sha=(x:Uint8Array|string)=>createHash('sha256').update(x).digest('hex');
const desc=JSON.parse(readFileSync(join(src,'patch-stage.json'),'utf8')),patch=readFileSync(join(src,'input.patch'),'utf8');if(sha(patch)!==desc.patchSha256)throw Error('base patch changed');
const {applyToolingPatchImagesV1}=await import(resolve(root,'🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts'));
const before=new Map<string,Uint8Array>(desc.files.map((x:any)=>{let b=readFileSync(x.path);if(sha(b)!==x.pre)throw Error('preimage changed '+x.path);return [x.path,b]}));const after=applyToolingPatchImagesV1(before,patch);for(const x of desc.files)if(sha(after.get(x.path)!)!==x.post)throw Error('postimage changed '+x.path);
const path=[...after.keys()].find(x=>x.endsWith('🎮️commands/📤️export-model/🦀️.rs'));if(!path)throw Error('mounted editor missing');let t=Buffer.from(after.get(path)!).toString();
const once=(a:string,b:string)=>{if(t.split(a).length!==2)throw Error('anchor: '+a);t=t.replace(a,b)};
once('use semio_os_kernel::os_store::snapshot_read::SnapshotRead;', 'use semio_os_kernel::os_store::snapshot_read::SnapshotRead;\nuse semio_os_kernel::InferenceValues;');
once('    original_storeys: OriginalStoreyLevels,\n',`    original_storeys: OriginalStoreyLevels,
    wall_placements: InferenceValues<Option<u64>>,
    wall_pending: Option<Option<u64>>,
    wall_pending_ordinal: usize,
    wall_emitted: bool,
    wall_host_ready: bool,
    wall_host: Option<u64>,
    wall_search_lower: usize,
    wall_search_upper: Option<usize>,
    wall_search_byte: usize,
`);
once('original_storeys: Default::default(), next_cold_column:', 'original_storeys: Default::default(), wall_placements: Default::default(), wall_pending: None, wall_pending_ordinal: 0, wall_emitted: false, wall_host_ready: false, wall_host: None, wall_search_lower: 0, wall_search_upper: None, wall_search_byte: 0, next_cold_column:');
once('        if !self.original_storeys.terminal_is_empty() { return self.original_storeys.retirement_demands(bytes); }',`        if self.wall_pending.is_some() { return Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Option<Option<u64>>>(), depth: 1, ..Default::default() }); }
        if !self.wall_placements.terminal_is_empty() { return self.wall_placements.retirement_demands(bytes); }
        if !self.original_storeys.terminal_is_empty() { return self.original_storeys.retirement_demands(bytes); }`);
once('    fn step_original_ifc(',readFileSync(join(import.meta.dir,'ifc-wall-placement-owner.rs.in'),'utf8')+'\n    fn step_original_ifc(');
once('        if !self.original_storeys.terminal_is_empty() {\n            let before = cx.retained_progress();',`        if self.wall_pending.is_some() {
            let before = cx.retained_progress();
            let reserved_before = cx.reserved_return_progress();
            if !cx.charge_retained_item(std::mem::size_of::<Option<Option<u64>>>(), 0, 0)? { return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() }); }
            self.wall_pending = None;
            return Ok(InteractiveJobCloseStep::Pending { progress: cx.fresh_retained_progress_since(before, reserved_before)? });
        }
        if !self.wall_placements.terminal_is_empty() {
            let before = cx.retained_progress();
            let reserved_before = cx.reserved_return_progress();
            self.wall_placements.close_step(cx).map_err(original_failure)?;
            return Ok(InteractiveJobCloseStep::Pending { progress: cx.fresh_retained_progress_since(before, reserved_before)? });
        }
        if !self.original_storeys.terminal_is_empty() {
            let before = cx.retained_progress();`);
once('self.access.terminal_is_empty() && self.original_storeys.terminal_is_empty() && self.snapshot_read.is_none()', 'self.access.terminal_is_empty() && self.wall_pending.is_none() && self.wall_placements.terminal_is_empty() && self.original_storeys.terminal_is_empty() && self.snapshot_read.is_none()');
once('        let writer = &mut self.writer;\n        let artifact = &mut self.artifact;',`        if self.writer.as_ref().and_then(|owner| owner.original()).and_then(StagedExport::stage) == Some("walls") {
            let fuel = cx.fuel_remaining();
            if !self.prepare_wall_turn(snapshot, cx)? {
                let stage = "bim-export-wall-placements";
                cx.set_stage(stage);
                return Ok(if fuel == cx.fuel_remaining() { ArtifactCommandWorkStep::Pending { stage, preview: ENCODE_PREVIEW } } else { ArtifactCommandWorkStep::Progress { stage, preview: ENCODE_PREVIEW } });
            }
        }
        let writer = &mut self.writer;
        let artifact = &mut self.artifact;
        let wall_pending = &mut self.wall_pending;
        let wall_pending_ordinal = &mut self.wall_pending_ordinal;
        let wall_emitted = &mut self.wall_emitted;
        let wall_host = &mut self.wall_host;
        let wall_host_ready = &mut self.wall_host_ready;
        let wall_search_lower = &mut self.wall_search_lower;
        let wall_search_upper = &mut self.wall_search_upper;
        let wall_search_byte = &mut self.wall_search_byte;
`);
once('            match writer.step(snapshot, inferred) {',readFileSync(join(import.meta.dir,'ifc-wall-placement-callback.rs.in'),'utf8')+'\n            match writer.step(snapshot, inferred) {');
once('cx, |inferred, cx| {', 'cx, |inferred, cx| -> Result<Option<Output>, OriginalTurnFailure> {');
once('return encode(format, snapshot, inferred).map(Some);', 'return encode(format, snapshot, inferred).map(Some).map_err(OriginalTurnFailure::from);');
once('if format == "bcf" { issues_output(snapshot, completed).map(Some) }', 'if format == "bcf" { issues_output(snapshot, completed).map(Some).map_err(OriginalTurnFailure::from) }');
after.set(path,Buffer.from(t));const rows=[...before.keys()].sort().map(path=>({path,pre:sha(before.get(path)!),post:sha(after.get(path)!)}));const combined=rows.map(({path})=>{const a=Buffer.from(before.get(path)!).toString(),b=Buffer.from(after.get(path)!).toString();if(!a.endsWith('\n')||!b.endsWith('\n'))throw Error('line endings');const aa=a.slice(0,-1).split('\n'),bb=b.slice(0,-1).split('\n');return ['diff --git a/'+path+' b/'+path,'--- a/'+path,'+++ b/'+path,'@@ -1,'+aa.length+' +1,'+bb.length+' @@',...aa.map(x=>'-'+x),...bb.map(x=>'+'+x),''].join('\n')}).join('');const checked=applyToolingPatchImagesV1(before,combined);for(const row of rows)if(sha(checked.get(row.path)!)!==row.post)throw Error('postimage');for(const x of desc.inputs??[])if(sha(readFileSync(x.path))!==x.sha256)throw Error('input');mkdirSync(dst);writeFileSync(join(dst,'input.patch'),combined,{flag:'wx'});writeFileSync(join(dst,'patch-stage.json'),JSON.stringify({...desc,patchSha256:sha(combined),files:rows},null,2)+'\n',{flag:'wx'});console.log(JSON.stringify({patch:sha(combined),rows:rows.length,editor:rows.find(x=>x.path===path)}));
