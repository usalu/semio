import {parsePatch,applyPatch} from 'diff';import {resolve} from 'node:path';
const dir='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/';
for(const name of ['door-schema','door-state','door-mutation-registry-rebased','door-editor-combined-draft','door-preview-owner-draft','door-opening-census-draft']){
 let matched=0,conflicts:string[]=[],created=0;
 const patch=await Bun.file(dir+name+'.patch').text();if(patch.startsWith('*** Begin Patch')){console.log(JSON.stringify({name,skipped:'structural format'}));continue}
 for(const h of parsePatch(patch)){
  const path=h.newFileName?.replace(/^b\//,'');if(!path)throw Error('missing path');const f=Bun.file(resolve(path));const exists=await f.exists();
  if(h.oldFileName==='/dev/null'){if(exists)conflicts.push(path+' (already exists)');else created++;continue}
  if(!exists||applyPatch(await f.text(),h,{fuzzFactor:0})===false)conflicts.push(path);else matched++;
 }
 console.log(JSON.stringify({name,matched,newPaths:created,conflicts}));
}
