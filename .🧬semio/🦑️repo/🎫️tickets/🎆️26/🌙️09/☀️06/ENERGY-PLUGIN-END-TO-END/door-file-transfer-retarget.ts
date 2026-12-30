import {parsePatch,applyPatch,createTwoFilesPatch,formatPatch} from 'diff';import {readFile,writeFile} from 'node:fs/promises';import {join} from 'node:path';
const root='/Users/ueli/.l/3f08/c/e4eedb829d55';
const dir='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/';
const editor='✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/';
const old=editor+'🖼️preview/',target=editor+'🔀️file-transfer/';
const created=new Map<string,string>();let output='';
for(const name of ['door-preview-contour-draft','door-preview-walk-draft','door-preview-frame-draft','door-media-source-draft']){
 for(const h of parsePatch(await readFile(dir+name+'.patch','utf8'))){
  const path=h.newFileName?.replace(/^b\//,'');if(!path)throw Error('missing path');
  if(path.startsWith(old)){
   if(h.oldFileName==='/dev/null'){const content=applyPatch('',h,{fuzzFactor:0});if(content===false)throw Error('new content '+path);created.set(path,content);}
  } else if(name==='door-preview-frame-draft')output+=formatPatch(h);
 }
}
const gates=parsePatch(await readFile(dir+'door-media-gated-mount-draft.patch','utf8'));
for(const h of gates){
 const path=h.newFileName!.replace(/^b\//,'');
 if(path.startsWith(old)){
  const content=created.get(path);if(content===undefined)throw Error('source owner missing');const next=applyPatch(content,h,{fuzzFactor:0});if(next===false)throw Error('source gate mismatch');created.set(path,next);
 }else{
  const before=await readFile(join(root,path),'utf8');const transformed=formatPatch(h).replaceAll('semio_s_artifact_energy_model_editor_preview::source::MediaSource','crate::file_transfer::source::MediaSource');
  const next=applyPatch(before,transformed,{fuzzFactor:0});if(next===false)throw Error('media gate mismatch');output+=createTwoFilesPatch('a/'+path,'b/'+path,before,next,'','',{context:3});
 }
}
for(const [path,content] of created){const dest=target+path.slice(old.length);if(await Bun.file(join(root,dest)).exists())throw Error('target already exists '+dest);output+=createTwoFilesPatch('/dev/null','b/'+dest,'',content,'','',{context:3});}
const main=target+'🦀️.rs',before=await readFile(join(root,main),'utf8');const insertion=['🚪️contour','🚪️walk','🚪️frame','🚪️ring','👁️source'].map((p,i)=>`#[path = "${p}/🦀️.rs"]\npub mod ${['contour','walk','frame','ring','source'][i]};`).join('\n')+'\n\n';
const anchor='use semio_plugin::kernel::{Effect, MEDIA_EXPORT_BASE64_ENCODING};';if(!before.includes(anchor))throw Error('file transfer anchor changed');const next=before.replace(anchor,insertion+anchor);output+=createTwoFilesPatch('a/'+main,'b/'+main,before,next,'','',{context:3});
const manifest=target+'📦️packages/🦀️rust/Cargo.toml',m=await readFile(join(root,manifest),'utf8');const needle='[dependencies]\n';if(!m.includes(needle))throw Error('manifest anchor changed');
const additions=['semio-framework-job = { workspace = true }','semio-framework-value-snapshot-read = { path = "../../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/📸️snapshot/👁️read/📦️packages/🦀️rust" }','semio-s-artifact-energy-model-native-mutations-lifecycle = { workspace = true }','semio-s-plugin-energy-engine-geometry = { workspace = true }'];
const mm=m.replace(needle,needle+additions.join('\n')+'\n');output+=createTwoFilesPatch('a/'+manifest,'b/'+manifest,m,mm,'','',{context:3});
await writeFile(dir+'door-file-transfer-retarget.patch',output);console.log('Retargeted',created.size,'new helper files; included lifecycle frame edits and fail-closed media gate.');
