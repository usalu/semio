import {registerHooks,stripTypeScriptTypes} from 'node:module';
import {fileURLToPath} from 'node:url';
import {spawnSync} from 'node:child_process';
import {test} from 'node:test';
import {strict as assert} from 'node:assert';
import {createHash} from 'node:crypto';
import {mkdtemp,mkdir,readFile,rm,writeFile} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
const owner=new URL('../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts',import.meta.url);
const script=new URL('./guarded-owner-all-patch.py',import.meta.url);
registerHooks({load(url,context,next){if(url===owner.href){const result=spawnSync('python3',[fileURLToPath(script),'--source'],{encoding:'utf8',maxBuffer:4e6});if(result.status!==0)throw Error(result.stderr);return {format:'module',source:stripTypeScriptTypes(result.stdout,{mode:'transform'}),shortCircuit:true};}return next(url,context);}});
const {withGuardedCheckoutEditsV1,verifyCheckoutSnapshotV1,readCheckoutSnapshotRowsV1}=await import(owner.href);
const {createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1}=await import('../../../../../../../🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts');
const sha=s=>createHash('sha256').update(s).digest('hex');
test('owner seals a write add delete candidate from a held base under issued control',async()=>{
 const dir=await mkdtemp(join(tmpdir(),'gw-')),live=join(dir,'live'),cache=join(dir,'cache');
 try{
  await mkdir(live);await writeFile(join(live,'a'),'base');await writeFile(join(live,'b'),'untouched');await writeFile(join(live,'gone'),'remove');await mkdir(join(live,'src'));await writeFile(join(live,'src','keep'),'keep');
  const request={workspace:live,environment:{SEMIO_LAND_CACHE:cache,SEMIO_LANGUAGE:'en'},entries:['a','b','gone','src'],retention:{minimumFreeBytes:0}};
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:'guarded-test',maximumElapsedMilliseconds:10000},{},Date.now()),async invocation=>{
   const control=createIssuedResourceControlV1(invocation,'guarded-test',0);
   await withGuardedCheckoutEditsV1(request,control,[{path:'a',base:sha('base'),bytes:Buffer.from('stage'),executable:false},{path:'src/new/file',base:null,bytes:Buffer.from('added'),executable:false},{path:'gone',base:sha('remove'),bytes:null,executable:false}],async(candidate,base)=>{
    assert.equal(candidate.origin,live);assert.notEqual(candidate.digest,base.digest);
    assert.equal(await readFile(join(candidate.root,'a'),'utf8'),'stage');assert.equal(await readFile(join(candidate.root,'b'),'utf8'),'untouched');
    assert.equal(await readFile(join(candidate.root,'src/new/file'),'utf8'),'added');await assert.rejects(readFile(join(candidate.root,'gone')));const rows=await readCheckoutSnapshotRowsV1(candidate.root);assert.equal(rows.get('a'),sha('stage'));assert.equal(rows.get('src/new/file'),sha('added'));assert.equal(rows.has('gone'),false);assert.equal(rows.get('b'),sha('untouched'));assert.equal(await readFile(join(base.root,'gone'),'utf8'),'remove');assert.equal(await readFile(join(base.root,'a'),'utf8'),'base');assert.equal((await verifyCheckoutSnapshotV1(candidate.root,{strictLinks:true})).ok,true);
   });
  });
 }finally{await rm(dir,{recursive:true,force:true});}
});

test('owner rejects stale, excluded, symlink, excessive and cancelled edits',async()=>{
 const dir=await mkdtemp(join(tmpdir(),'gr-')),live=join(dir,'live'),cache=join(dir,'cache');
 try{
  const {symlink}=await import('node:fs/promises');
  await mkdir(live);await mkdir(join(live,'src'));await writeFile(join(live,'src','a'),'base');await symlink(dir,join(live,'src','link'));
  const request={workspace:live,environment:{SEMIO_LAND_CACHE:cache,SEMIO_LANGUAGE:'en'},entries:['src'],retention:{minimumFreeBytes:0}};
  const invoke=async(edits,cancel=false)=>withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:'guarded-reject',maximumElapsedMilliseconds:10000},{},Date.now()),async invocation=>{
   const stop=new AbortController();if(cancel)stop.abort();const control=createIssuedResourceControlV1(invocation,'guarded-reject',0,stop.signal);
   return withGuardedCheckoutEditsV1(request,control,edits,async()=>assert.fail('rejected edit entered body'));
  });
  const add=path=>({path,base:null,bytes:Buffer.from('x'),executable:false});
  await assert.rejects(invoke([{path:'src/a',base:sha('stale'),bytes:Buffer.from('x'),executable:false}]));
  await assert.rejects(invoke([add('outside/x')]));
  await assert.rejects(invoke([add('src/link/x')]));
  await assert.rejects(invoke(Array.from({length:1025},(_,i)=>add(`src/${i}`))));
  await assert.rejects(invoke([add('src/cancel')],true));
  assert.equal(await readFile(join(live,'src/a'),'utf8'),'base');
 }finally{await rm(dir,{recursive:true,force:true});}
});
