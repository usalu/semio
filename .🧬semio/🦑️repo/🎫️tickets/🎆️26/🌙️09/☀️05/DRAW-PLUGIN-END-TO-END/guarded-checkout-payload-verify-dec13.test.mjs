import {registerHooks,stripTypeScriptTypes} from 'node:module';
import {test} from 'node:test';
import {strict as assert} from 'node:assert';
import {createHash} from 'node:crypto';
import {mkdtemp,mkdir,readFile,rm,writeFile} from 'node:fs/promises';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';

const owner=new URL('../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts',import.meta.url);
const candidate=new URL('./🗑️generated/gcv.ts',import.meta.url);
registerHooks({load(url,context,next){if(url===owner.href)return {format:'module',source:stripTypeScriptTypes(readFileSync(candidate,'utf8'),{mode:'transform'}),shortCircuit:true};return next(url,context);}});
const {withGuardedCheckoutEditsV1,verifyCheckoutSnapshotV1}=await import(owner.href);
const {createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1}=await import('../../../../../../../🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts');
const sha=value=>createHash('sha256').update(value).digest('hex');

test('checkout owner verifies pinned bytes and keeps the accepted copy through asynchronous capture',async()=>{
 const dir=await mkdtemp(fileURLToPath(new URL('./🗑️generated/gv-',import.meta.url))),live=join(dir,'live'),cache=join(dir,'cache');
 try{
  await mkdir(live);await writeFile(join(live,'a'),'base');await writeFile(join(live,'untouched'),'original');
  const request={workspace:live,environment:{SEMIO_LAND_CACHE:cache,SEMIO_LANGUAGE:'en'},entries:['a','untouched'],retention:{minimumFreeBytes:0}};
  const bytes=Buffer.from('staged');
  const edit={path:'a',base:sha('base'),after:sha(bytes),bytes,executable:false};
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:'guarded-test',maximumElapsedMilliseconds:10000},{},Date.now()),async invocation=>{
   const control=createIssuedResourceControlV1(invocation,'guarded-test',0);
   const pending=withGuardedCheckoutEditsV1(request,control,[edit],async(candidate,base)=>{
    assert.equal(await readFile(join(candidate.root,'a'),'utf8'),'staged');
    assert.equal(await readFile(join(candidate.root,'untouched'),'utf8'),'original');
    assert.equal(await readFile(join(base.root,'a'),'utf8'),'base');
    assert.equal((await verifyCheckoutSnapshotV1(candidate.root,{strictLinks:true})).ok,true);
   });
   bytes.fill(120);
   await pending;
   await assert.rejects(withGuardedCheckoutEditsV1(request,control,[edit],async()=>assert.fail('mismatched bytes entered candidate')),/Guarded output digest mismatch/);
   await assert.rejects(withGuardedCheckoutEditsV1(request,control,[{...edit,bytes:null}],async()=>assert.fail('invalid deletion entered candidate')),/Guarded output digest mismatch/);
   const cases=JSON.parse(await readFile(new URL('./guarded-checkout-payload-cases-dec13.json',import.meta.url),'utf8'));
   for(const item of cases){
    const changed={path:'a',base:sha('base'),after:item.after,bytes:item.payload===null?null:Buffer.from(item.payload),executable:false};
    const run=()=>withGuardedCheckoutEditsV1(request,control,[changed],async candidate=>{
     if(item.payload===null)await assert.rejects(readFile(join(candidate.root,'a')));
     else assert.equal(await readFile(join(candidate.root,'a'),'utf8'),item.payload);
    });
    if(item.accepted)await run();else await assert.rejects(run(),/Guarded output digest mismatch/);
   }
  });
  assert.equal(await readFile(join(live,'a'),'utf8'),'base');
 }finally{await rm(dir,{recursive:true,force:true});}
});
