import {readFileSync,writeFileSync,mkdirSync,existsSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {join,resolve} from 'node:path';
const root=process.cwd(), gen=join(import.meta.dir,'🗑️generated'), src=join(gen,'rb'), dst=join(gen,'rc');if(existsSync(dst))throw Error('rc exists');
const sha=(x:Uint8Array|string)=>createHash('sha256').update(x).digest('hex');
const desc=JSON.parse(readFileSync(join(src,'patch-stage.json'),'utf8')),patch=readFileSync(join(src,'input.patch'),'utf8');if(sha(patch)!==desc.patchSha256)throw Error('base patch changed');
const {applyToolingPatchImagesV1}=await import(resolve(root,'🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts'));
const before=new Map<string,Uint8Array>(desc.files.map((x:any)=>{let b=readFileSync(x.path);if(sha(b)!==x.pre)throw Error('preimage changed '+x.path);return [x.path,b]}));
const after=applyToolingPatchImagesV1(before,patch);for(const x of desc.files)if(sha(after.get(x.path)!)!==x.post)throw Error('postimage changed '+x.path);
for(const name of ['input.patch','test.patch']){const part=readFileSync(join(gen,'storey-authority',name),'utf8');const header=part.match(/^--- a\/(.+)$/m);if(!header)throw Error('missing path');const path=header[1]!;if(before.has(path))throw Error('overlap');const bytes=readFileSync(path);const image=applyToolingPatchImagesV1(new Map([[path,bytes]]),part);before.set(path,bytes);after.set(path,image.get(path)!);}
const editor=[...after.keys()].find(x=>x.includes('🎮️commands/📤️export-model/🦀️.rs'));if(!editor)throw Error('editor missing');let text=Buffer.from(after.get(editor)!).toString();
const once=(a:string,b:string)=>{if(text.split(a).length!==2)throw Error('editor anchor '+a);text=text.replace(a,b)};
once("        snapshot: &ModelSnapshot,\n        cx: &mut StepContext<'_>,\n    ) -> Result<ArtifactCommandWorkStep<EditorApp<BimModelApp>>, OriginalTurnFailure> {\n        let fuel = cx.fuel_remaining();",`        snapshot: &ModelSnapshot,
        revision: [u8; 32],
        cx: &mut StepContext<'_>,
    ) -> Result<ArtifactCommandWorkStep<EditorApp<BimModelApp>>, OriginalTurnFailure> {
        let read = self.snapshot_read.as_ref().and_then(|owner| owner.original())
            .ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "original IFC snapshot read is retiring"))?;
        let fuel = cx.fuel_remaining();`);
once('self.original_storeys.step(snapshot, cx)', 'self.original_storeys.step(read, revision, cx)');
once('self.original_storeys.get(snapshot, id)', 'self.original_storeys.get(read, id)');
once('self.step_original_ifc(format, schema, snapshot, cx)', 'self.step_original_ifc(format, schema, snapshot, input.operation.canonical_base_revision, cx)');
after.set(editor,Buffer.from(text));
const rows=[...before.keys()].sort().map(path=>({path,pre:sha(before.get(path)!),post:sha(after.get(path)!)}));
const combined=rows.map(({path})=>{const a=Buffer.from(before.get(path)!).toString(),b=Buffer.from(after.get(path)!).toString();if(!a.endsWith('\n')||!b.endsWith('\n'))throw Error('line endings');const aa=a.slice(0,-1).split('\n'),bb=b.slice(0,-1).split('\n');return ['diff --git a/'+path+' b/'+path,'--- a/'+path,'+++ b/'+path,'@@ -1,'+aa.length+' +1,'+bb.length+' @@',...aa.map(x=>'-'+x),...bb.map(x=>'+'+x),''].join('\n')}).join('');
const verified=applyToolingPatchImagesV1(before,combined);for(const row of rows)if(sha(verified.get(row.path)!)!==row.post)throw Error('combined mismatch '+row.path);for(const x of desc.inputs??[])if(sha(readFileSync(x.path))!==x.sha256)throw Error('input changed');mkdirSync(dst);writeFileSync(join(dst,'input.patch'),combined,{flag:'wx'});writeFileSync(join(dst,'patch-stage.json'),JSON.stringify({...desc,patchSha256:sha(combined),files:rows},null,2)+'\n',{flag:'wx'});console.log(JSON.stringify({patch:sha(combined),rows:rows.length,editor:rows.find(x=>x.path===editor)}));
