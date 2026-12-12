import { readFileSync, writeFileSync, mkdirSync, existsSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { resolve } from 'node:path';
const root=process.cwd(), gen=resolve(import.meta.dir,'🗑️generated'), src='✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/🎟️original-storeys/🦀️.rs';
const orig=readFileSync(src,'utf8'); let next=orig;
const once=(from:string,to:string)=>{if(next.split(from).length!==2)throw Error('anchor: '+from);next=next.replace(from,to)};
once('    source: Option<usize>,\n','');
once('/// 🎟️ Plans and publishes storey levels',`#[derive(Clone, Copy, PartialEq, Eq)]
struct Source {
    lease: (usize, u16, u64),
    parent: usize,
    operation: semio_framework_job::OperationId,
    generation: semio_framework_job::Generation,
    revision: [u8; 32],
}

/// 🎟️ Plans and publishes storey levels`);
once('    values: InferenceValues<StoreyLevel>,\n', '    values: InferenceValues<StoreyLevel>,\n    source: Option<Source>,\n');
const a=next.indexOf('    pub fn step(&mut self, snapshot: &ModelSnapshot, cx:'),b=next.indexOf('        let count = snapshot.storeys.len();',a);if(a<0||b<0)throw Error('step anchors');
next=next.slice(0,a)+`    pub fn step(&mut self, read: &semio_os_kernel::os_store::snapshot_read::SnapshotRead<ModelSnapshot>, revision: [u8; 32], cx: &mut StepContext<'_>) -> Result<bool, InferenceWorkFailure> {
        if cx.is_cancelled() {
            return Err(InferenceError::Cancelled.into());
        }
        let source = Source {
            lease: read.lease_identity().ok_or_else(|| ValueError::invariant("original storeys require an issued read"))?,
            parent: cx.original_source_parent()?.source_identity()?,
            operation: cx.operation(),
            generation: cx.generation(),
            revision,
        };
        if !read.commit_authority_matches(source.generation.0, revision) || self.source.is_some_and(|owned| owned != source) {
            return Err(ValueError::invariant("original storey source changed").into());
        }
        let snapshot = read.try_get().ok_or_else(|| ValueError::invariant("original storey read has retired"))?;
        if self.source.is_none() {
            self.values.admit_source_step(cx)?;
            if !self.values.terminal_is_empty() {
                self.source = Some(source);
            }
            return Ok(false);
        }
`+next.slice(b);
const c=next.indexOf('    pub fn get(&self, snapshot: &ModelSnapshot, key:'),e=next.indexOf('        let (mut low, mut high)',c);if(c<0||e<0)throw Error('get anchors');
next=next.slice(0,c)+`    pub fn get(&self, read: &semio_os_kernel::os_store::snapshot_read::SnapshotRead<ModelSnapshot>, key: &str) -> Option<StoreyLevel> {
        let source = self.source?;
        if read.lease_identity() != Some(source.lease) || !read.commit_authority_matches(source.generation.0, source.revision) {
            return None;
        }
        let snapshot = read.try_get()?;
`+next.slice(e);
once('        if self.values.terminal_is_empty() { Ok(true) } else { self.values.close_step(cx) }',`        if let Some(source) = self.source {
            if source.operation != cx.operation() || source.generation != cx.generation() || source.parent != cx.original_source_parent()?.source_identity()? {
                return Err(ValueError::invariant("original storey retirement authority changed").into());
            }
        }
        if !self.values.terminal_is_empty() && !self.values.close_step(cx)? { return Ok(false); }
        self.source = None;
        self.position = Position::default();
        Ok(true)`);
const old=orig.trimEnd().split('\n'),nw=next.trimEnd().split('\n'), patch=['diff --git a/'+src+' b/'+src,'--- a/'+src,'+++ b/'+src,'@@ -1,'+old.length+' +1,'+nw.length+' @@',...old.map(x=>'-'+x),...nw.map(x=>'+'+x),''].join('\n');
const {applyToolingPatchImagesV1}=await import(resolve(root,'🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts'));
const out=applyToolingPatchImagesV1(new Map([[src,Buffer.from(orig)]]),patch);if(Buffer.from(out.get(src)!).toString()!==next)throw Error('postimage mismatch');
const dest=resolve(gen,'storey-authority');if(existsSync(dest))throw Error('stage exists');mkdirSync(dest);writeFileSync(resolve(dest,'input.patch'),patch,{flag:'wx'});const sha=(v:string)=>createHash('sha256').update(v).digest('hex');writeFileSync(resolve(dest,'sources.json'),JSON.stringify([{path:src,pre:sha(orig),post:sha(next)}],null,2)+'\n',{flag:'wx'});console.log(JSON.stringify({patch:sha(patch),pre:sha(orig),post:sha(next)}));
