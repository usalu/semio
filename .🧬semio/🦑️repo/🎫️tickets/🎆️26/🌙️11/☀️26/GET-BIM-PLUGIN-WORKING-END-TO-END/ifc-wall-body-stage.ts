
import {readFileSync,writeFileSync,mkdirSync,existsSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {join,resolve} from 'node:path';
const root=process.cwd(), gen=join(import.meta.dir,'🗑️generated'), src=join(gen,'rd'), dst=join(gen,'re');if(existsSync(dst))throw Error('re exists');
const sha=(x:Uint8Array|string)=>createHash('sha256').update(x).digest('hex');
const desc=JSON.parse(readFileSync(join(src,'patch-stage.json'),'utf8')),patch=readFileSync(join(src,'input.patch'),'utf8');if(sha(patch)!==desc.patchSha256)throw Error('base patch changed');
const {applyToolingPatchImagesV1}=await import(resolve(root,'🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts'));
const before=new Map<string,Uint8Array>(desc.files.map((x:any)=>{let b=readFileSync(x.path);if(sha(b)!==x.pre)throw Error('preimage changed '+x.path);return [x.path,b]}));const after=applyToolingPatchImagesV1(before,patch);for(const x of desc.files)if(sha(after.get(x.path)!)!==x.post)throw Error('postimage changed '+x.path);
const path=[...after.keys()].find(x=>x.endsWith('🏗️ifc/🏰️walls/🦀️.rs'));if(!path)throw Error('wall writer missing');let t=Buffer.from(after.get(path)!).toString();
const once=(a:string,b:string)=>{if(t.split(a).length!==2)throw Error('anchor: '+a);t=t.replace(a,b)};
once('writer::{en, real, refs, rf, unset, Schema, V}', 'writer::{en, real, refs, rf, unset, Ifc, Schema, V}');
once('context::{Export, Quantity}', 'context::{Export, Quantity, StoreyRef}');
once('::wall_layout::WallLayout;', '::wall_layout::{WallLayout, WallShape};');
let a=t.indexOf('fn axis_curve('),b=t.indexOf('fn frame_depth(',a);if(a<0||b<0)throw Error('axis anchors');t=t.slice(0,a)+t.slice(b);
const seam=readFileSync(join(import.meta.dir,'ifc-wall-body-seam.rs.in'),'utf8');const anchor="fn wall(x: &mut Export<'_>, id: &str, wall: &Wall) -> Option<u64> {";once(anchor,seam+"\n"+anchor);
a=t.indexOf('    if layout.thickness <= 0.0',t.indexOf('fn wall(x:'));b=t.indexOf('    let body = x.ifc.shape',a);if(a<0||b<0)throw Error('body anchors');t=t.slice(0,a)+`    let (placement, item, kind, curve, standard) = match wall_body(&mut x.ifc, wall, storey, WallBody::Inferred(layout)) {
        Ok(result) => result,
        Err(reason) => { x.skip("wall", id, reason); return None; }
    };
    let (left, z) = (layout.offset_left, layout.base_z - storey.elevation);
`+t.slice(b);after.set(path,Buffer.from(t));
const rows=[...before.keys()].sort().map(path=>({path,pre:sha(before.get(path)!),post:sha(after.get(path)!)}));const combined=rows.map(({path})=>{const a=Buffer.from(before.get(path)!).toString(),b=Buffer.from(after.get(path)!).toString();if(!a.endsWith('\n')||!b.endsWith('\n'))throw Error('line endings');const aa=a.slice(0,-1).split('\n'),bb=b.slice(0,-1).split('\n');return ['diff --git a/'+path+' b/'+path,'--- a/'+path,'+++ b/'+path,'@@ -1,'+aa.length+' +1,'+bb.length+' @@',...aa.map(x=>'-'+x),...bb.map(x=>'+'+x),''].join('\n')}).join('');const checked=applyToolingPatchImagesV1(before,combined);for(const row of rows)if(sha(checked.get(row.path)!)!==row.post)throw Error('postimage');for(const x of desc.inputs??[])if(sha(readFileSync(x.path))!==x.sha256)throw Error('input');mkdirSync(dst);writeFileSync(join(dst,'input.patch'),combined,{flag:'wx'});writeFileSync(join(dst,'patch-stage.json'),JSON.stringify({...desc,patchSha256:sha(combined),files:rows},null,2)+'\n',{flag:'wx'});console.log(JSON.stringify({patch:sha(combined),rows:rows.length,writer:rows.find(x=>x.path===path)}));
