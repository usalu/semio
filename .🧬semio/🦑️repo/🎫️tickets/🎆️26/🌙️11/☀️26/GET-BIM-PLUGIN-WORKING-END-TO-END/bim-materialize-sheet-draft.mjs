/** 🧰 Assembles a proposed Sheet Place source layer from exact frozen preimages and pinned reviewed changes. */
import fs from 'node:fs';
import {landChangesetV1} from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts';
const [output,...additionalPatches]=process.argv.slice(2);
if(!/^sheet-draft-[a-z0-9-]+\.json$/u.test(output??"")||additionalPatches.some(name=>!/^bim-[a-z0-9-]+\.patch$/u.test(name)))throw Error("Provide a fresh sheet-draft receipt filename and any extra reviewed BIM patches");
const ticket=import.meta.dirname,g=ticket+'/🗑️generated';
const anchor=JSON.parse(fs.readFileSync(g+'/ame-source.json','utf8')),root=anchor.snapshot;
if(anchor.stage!=='am'||anchor.sourceCut!=='11ee309f406c95cbf112c7ba8ec810dcac07810c88033397afe5377387a3c7d0')throw Error('The reviewed frozen checkout anchor changed');
const parents=new Map(), sha=b=>Bun.SHA256.hash(b,'hex');
for(const stage of [...fs.readdirSync(g+'/am').sort().map(n=>'am/'+n),'rff','ime','preview','export','compiler']){
 const dir=g+'/'+stage,{entries}=landChangesetV1(dir);
 for(const row of entries)parents.set(row.path,{row,dir});
}
const parent=path=>{
 const saved=parents.get(path);
 if(!saved)return fs.readFileSync(root+'/'+path,'utf8');
 if(saved.row.op!=='write')throw Error('parent path deleted');
 const bytes=fs.readFileSync(saved.dir+'/objects/'+saved.row.after);
 if(sha(bytes)!==saved.row.after)throw Error('parent object hash mismatch');
 return bytes.toString('utf8');
};
const names=['bim-funded-reference.patch','bim-recent-native.patch','bim-sheet-reference.patch','bim-wgpu-focus-close.patch','bim-react-focus-projection.patch','bim-close-window-dispatch.patch',...additionalPatches];
const rows=[],patchPins=[],seen=new Set(),objects=new Map();
for(const name of names){
 const patch=fs.readFileSync(ticket+'/'+name,'utf8');
 patchPins.push([name,sha(patch)]);
 for(const field of patch.split(/(?=^--- (?:a\/|\/dev\/null))/m).filter(s=>s.startsWith('--- '))){
  const lines=field.trimEnd().split('\n'), before=lines.shift().split('\t')[0].slice(4), after=lines.shift().split('\t')[0].slice(4);
  const path=after.slice(2);
  try{
   if(!after.startsWith('b/')||before!=='a/'+path)throw Error('requires a new or moved source review');
   if(seen.has(path))throw Error('overlaps a preceding draft');
   seen.add(path);
   const original=parent(path), body=original.split('\n');let offset=0;
   while(lines.length){
    const header=lines.shift(),m=/^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@/.exec(header);
    if(!m)throw Error('unexpected hunk header');
    const remove=[],add=[];
    while(lines.length&&/^[ +-]/.test(lines[0])){
     const l=lines.shift();
     if(l[0]!=='+')remove.push(l.slice(1));if(l[0]!=='-')add.push(l.slice(1));
    }
    if(lines[0]?.startsWith('\\'))throw Error('needs newline mode review');
    if(remove.length!==Number(m[2]??1)||add.length!==Number(m[4]??1))throw Error('hunk length disagrees');
    if(!remove.length)throw Error('hunk needs exact context');
    const matches=body.flatMap((_,i)=>remove.every((l,j)=>body[i+j]===l)?[i]:[]);
    if(matches.length!==1)throw Error('hunk at '+m[1]+' has '+matches.length+' exact parent matches');
    if(matches[0]<offset)throw Error('hunks are out of order');
    body.splice(matches[0],remove.length,...add);
    offset=matches[0]+add.length;
   }
   const next=body.join('\n');
   if(next===original)throw Error('draft makes no source change');
   rows.push({name,path,before:sha(original),after:sha(next)});objects.set(path,next);
  }catch(error){rows.push({name,path,filePin:sha(field),error:error.message});}
 }
}
const missing=rows.filter(r=>r.error),fitted=rows.length-missing.length;
const livePaths=['🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/♻️slice-reducers/🟦️.ts','🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🕹️shell-store/🟦️.ts','🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🗃️state-shapes/🟦️.ts','🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🕹️shell-store/🎯️window-focus/🟦️.ts','🧰️framework/🔨️modules/🛂️manifest/👁️view-state-and-public-invocation/🟦️.ts','🧰️framework/🔨️modules/🛂️manifest/🪟️view-context/🧬️schema/🔣️.json'];

const manual=[
 ['bim-sheet-gesture-layer-fragment-0550.json','bim-sheet-reference.patch','3278b5468a6bebb1d931190ace9db6a1f4ed946fc7bdf842a328303bed4adc20'],
 ['bim-funded-reference-fields-fragment-0553.json','bim-funded-reference.patch','8bdfe984a44f30a25cbb3ae1dae2745fb232350a5fb1942c2b31fe2d51b5f804'],
 ['bim-funded-lowpoly-fixture-fragment-0603.json','bim-funded-reference.patch','d7077137ee9c01af14f4a674cbab0d46688a31744bc15b1e4869634f41eb580c'],
];
const viewportPreview=fs.readFileSync(ticket+'/bim-sheet-preview-projection-fragment-0732.json','utf8');
if(sha(viewportPreview)!=='7f2f3001a88cf869cb9d1874958eb0dbffa7475902c7ca6386b66754a8e89fd3')throw Error('Viewport preview fragment differs from the reviewed bytes');
const existing=JSON.parse(viewportPreview);
const shell=JSON.parse(fs.readFileSync(ticket+'/bim-shell-sync-release-fragment-0640.json','utf8'));
const iconCache=fs.readFileSync(ticket+'/bim-icon-cache-layer-0735.json','utf8');
if(sha(iconCache)!=='22cd4bd438e95cdd1c42d9b8e57d40983a62fb682728a376f4d13cdb3e5ecbab')throw Error('Icon cache fragment differs from the reviewed bytes');
const layer=[...(Array.isArray(existing)?existing:existing.changes),...shell,...JSON.parse(iconCache)];
const approved=new Map(manual.map(([fragment,patch,filePin])=>{
 const row=JSON.parse(fs.readFileSync(ticket+'/'+fragment,'utf8'));
 return [row.path,{row,patch,filePin}];
}));
layer.push(...Array.from(approved.values(),review=>review.row));
for(const row of rows){
 if(row.error){
  const review=approved.get(row.path);
  if(!review||review.patch!==row.name||review.filePin!==row.filePin)throw Error(row.name+' '+row.path+' '+row.error);
  approved.delete(row.path);
  continue;
 }
 layer.push({stage:row.path.startsWith('✏️s/')?'guest':'host',path:row.path,before:row.before,after:row.after,source:'object'});
}
if(approved.size)throw Error('A manual reconciliation no longer matches an unresolved file');
const expectedLive=['a1ea09d8ac63edd79edb815a22ca4e855556295888b6251886c98cd7f33c4c1e','cc8c363ffc7eaef40572211ce8773bcca1db6ad6daa7b8b95c530d2d6f95f2e8','e9e7a52ff347dfd89b0f549f6d5b889bfedcac98a013ebe9cfff0e8b7ad62e93','c918dce84e8d490904c25744c7c24076e1a56a8dc2e25f6116d884dfc1aef823','97297bfeb3c917ef56c1ef14223b66d318383b52af216b9a977c680055b73732','5dddb12b9694a94f0ad5d5a8a1136e4ee74dc5ffff511e5c2fd53cb54d40c10c'];
for(const [i,p]of livePaths.entries()){
 const next=fs.readFileSync(p,'utf8');
 if(sha(next)!==expectedLive[i])throw Error('Live input differs from reviewed '+p);
 let before;
 try{before=sha(parent(p));}catch(e){if(e.code!=='ENOENT')throw e;before=null;}
 layer.push({stage:'host',path:p,before,after:sha(next),source:'object'});
 objects.set(p,next);
}
const extraLayers=[
 ['bim-sheet-scale-handle-layer-0748.json','80754e68b0469a3ad7294a3897d1c707f94622e67ab78b344f173b93422d687a'],
 ['bim-sheet-scale-motion-layer-0751.json','0e4de950071c26d3b1ca892fef3020ebf813e52d86c777135c7d7675aef49d32'],
 ['bim-sheet-artwork-layer-0747.json','bf961696a47a4fa0d99b3c8a4e60f5abd706ca4496078bb664730597e6d1e00f'],
 ['bim-bcf-case-fragment-0747.json','4d2f18b171b90ecf14e5cc05318bf969657a842b2f4e34e5921c59774fce6aa4'],
 ['bim-plan-selection-fragment-0752.json','89643eff7be7ff760e165f5f9e49659004d31f43154a51851814d79c9bf8803a'],
 ['bim-snap-visible-fragment-0757.json','c58376b8d674076296b74753893e286789f4737b90133194d5c212f90a1f5d6f'],
 ['bim-plan-menu-fragment-0803.json','7487fe0e0c53c79492df71d78742f816e21549727a4262dfd35e98ebbbbb3373'],
 ['bim-section-crop-fragment-0810.json','d016f02d36e3b307de39be7bc2ac5e4d3ad366d72dc52d5ab9c01d15c6ca0b08'],
 ['bim-sheet-dxf-underlays-fragment-0818.json','44ef397d4ba11a2292f97d8d55c7e25848eab0cb9dd107cc6ec992695f1eee41'],
 ['bim-dxf-block-retire-fragment-0827.json','27e83c61149fc176d907479913de186357e895117a3b78ca8f401e745191e9d7'],
 ['bim-flat-r12-writer-fragment-0824.json','260f04708b5b3c82a1d1b9543c424498737c33e21bb6cce45fa1de99e5166793'],
 ['bim-sheet-r12-writer-fragment-0826.json','fe57da864f93633ad436d95b9af51e29744ff9ee031b66e3403d767b1f4ec15e'],
 ['bim-dxf-used-patterns-fragment-0828.json','2c291e42140e4ac3a2728e08a7196f85626b658f53c582236e3e82cf4e33d547'],
 ['bim-plan-image-selection-fragment-1607.json','125c86190caddc3b43f2945df22cfa8ac350fb816c3ca71d27e5c3c82ab5c3e3'],
 ['bim-dxf-dash-identity-fragment-1613.json','a73a620fffa7ded6003c53dfb62ef35be20b8b6c2605bbbc6db7d616558ec7d3'],
 ['bim-flat-r12-table-turns-fragment-1618.json','cb30090cf1cf71df8c1a9ca7caeb3ab47babfcde56d0e6d43bb831e268a21bbf'],
 ['bim-dxf-sheet-command-fragment-1624.json','3e3244dc29d8842f354f8e82f2f11f85cd826b55e6d5082d54f6949d3103bb13'],
];
for(const [name,pin] of extraLayers){
 const bytes=fs.readFileSync(ticket+'/'+name,'utf8');
 if(sha(bytes)!==pin)throw Error('Followup fragment differs from the reviewed bytes '+name);
 for(const row of JSON.parse(bytes)){
  const index=layer.findIndex(current=>current.path===row.path);
  if(index<0){
   layer.push(row);
   continue;
  }
  const current=layer[index];
  if(current.after!==row.before||current.stage!==row.stage||row.source!=='object')throw Error('Followup preimage mismatch '+row.path);
  layer[index]={...current,after:row.after,source:row.source};
  objects.delete(row.path);
 }
}
const paths=new Set();
for(const row of layer){
 if(paths.has(row.path))throw Error('Duplicate layer path '+row.path);
 paths.add(row.path);
 let before;
 try{before=sha(parent(row.path));}catch(e){if(e.code!=='ENOENT')throw e;before=null;}
 if(before!==row.before)throw Error('Preimage mismatch '+row.path);
 const relative=row.path.split('/');
 if(relative.length===0||row.path.length>255||relative.some(p=>!p||p==='..'||p==='.')||!(/\.(rs|tsx?|json)$/u.test(row.path)))throw Error('Layer path forbidden '+row.path);
}
for(const row of layer){
 const out=g+'/sheet-objects/'+row.after,payload=objects.get(row.path);
 if(payload!==undefined&&!fs.existsSync(out))fs.writeFileSync(out,payload,{flag:'wx'});
 if(sha(fs.readFileSync(out))!==row.after)throw Error('Escrow object invalid '+row.path);
}
const review={schema:'semio.bim.source-layer-review/v1',changes:layer};
const bytes=JSON.stringify(review,null,2)+'\n';fs.writeFileSync(g+'/'+output,bytes,{flag:'wx'});
console.log(JSON.stringify({paths:layer.length,guest:layer.filter(r=>r.stage==='guest').length,host:layer.filter(r=>r.stage==='host').length,sourceDraft:patchPins,sha256:sha(bytes)}));