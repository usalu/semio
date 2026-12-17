import {test} from 'bun:test';
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdir,mkdtemp,readFile,rm,writeFile} from 'node:fs/promises';
import {readFileSync,writeFileSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import {join} from 'node:path';

const framework=new URL('../../../../../../../🧰️framework/',import.meta.url);
const land=new URL('🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts',framework);
const checkout=new URL('🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts',framework);
const candidates=new Map([
 [fileURLToPath(land),readFileSync(new URL('./🗑️generated/gl.ts',import.meta.url),'utf8')],
 [fileURLToPath(checkout),readFileSync(new URL('./🗑️generated/gcv.ts',import.meta.url),'utf8')],
]);
Bun.plugin({name:'Pinned land and checkout owners',setup(builder){
 for(const [path,contents] of candidates)builder.onLoad({filter:new RegExp('^'+RegExp.escape(path)+'$','u')},()=>({contents,loader:'ts'}));
}});
const {landCheckoutV1,landStageGenerationV1,withLandStageWriterV1}=await import(land.href);
const {withGuardedCheckoutEditsV1,verifyCheckoutSnapshotV1}=await import(checkout.href);
const {createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1}=await import(new URL('🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts',framework).href);
const sha=(value:Uint8Array|string)=>createHash('sha256').update(value).digest('hex');

test('pinned stage generation flows into the held checkout and refuses altered generations and bytes',async()=>{
 const dir=await mkdtemp(fileURLToPath(new URL('./🗑️generated/lc-',import.meta.url)));
 const workspace=join(dir,'live'),stage=join(dir,'stage');
 try{
  await mkdir(workspace);await writeFile(join(workspace,'a'),'base');await writeFile(join(workspace,'b'),'unchanged');
  landCheckoutV1(workspace,stage,['a'],{lane:'agent',title:'Pinned generation test'},workspace);
  const file=join(stage,'tree','a');
  withLandStageWriterV1(stage,()=>writeFileSync(file,'selected'));
  const pin=landStageGenerationV1(workspace,stage,undefined).digest;
  withLandStageWriterV1(stage,()=>writeFileSync(file,'changed'));
  assert.throws(()=>landStageGenerationV1(workspace,stage,pin),/pinned digest/);
  withLandStageWriterV1(stage,()=>writeFileSync(file,'selected'));
  const generation=landStageGenerationV1(workspace,stage,pin);
  assert.equal(generation.edits.length,1);
  assert.equal(generation.edits[0].after,sha('selected'));
  withLandStageWriterV1(stage,()=>writeFileSync(file,'later'));
  const request={workspace,environment:{SEMIO_LAND_CACHE:join(dir,'cache'),SEMIO_LANGUAGE:'en'},entries:['a','b'],retention:{minimumFreeBytes:0}};
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:'land-checkout-test',maximumElapsedMilliseconds:10000},{},Date.now()),async invocation=>{
   const control=createIssuedResourceControlV1(invocation,'land-checkout-test',0);
   await withGuardedCheckoutEditsV1(request,control,generation.edits,async(candidate,base)=>{
    assert.equal(await readFile(join(candidate.root,'a'),'utf8'),'selected');
    assert.equal(await readFile(join(candidate.root,'b'),'utf8'),'unchanged');
    assert.equal(await readFile(join(base.root,'a'),'utf8'),'base');
    assert.equal((await verifyCheckoutSnapshotV1(candidate.root,{strictLinks:true,immutableFiles:true})).ok,true);
   });
   generation.edits[0].bytes[0]^=1;
   await assert.rejects(withGuardedCheckoutEditsV1(request,control,generation.edits,async()=>assert.fail('altered stage bytes entered checkout')),/Guarded output digest mismatch/);
  });
  assert.equal(await readFile(join(workspace,'a'),'utf8'),'base');
  assert.throws(()=>landStageGenerationV1(workspace,stage,pin),/pinned digest/);
 }finally{await rm(dir,{recursive:true,force:true});}
});
