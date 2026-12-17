import {registerHooks,stripTypeScriptTypes} from 'node:module';
import {spawnSync} from 'node:child_process';
import {readFileSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import {test} from 'node:test';
import {strict as assert} from 'node:assert';
import {createHash} from 'node:crypto';
import {mkdtemp,mkdir,writeFile,readFile,rm} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
const base='../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/';
const owner=new URL(base+'🎛️commands/🛠️dev/📸️cut/🟦️.ts',import.meta.url),script=new URL('./playground-candidate-patch.py',import.meta.url);
const checkout=new URL('../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts',import.meta.url),checkoutScript=new URL('./guarded-owner-all-patch.py',import.meta.url);
registerHooks({load(url,ctx,next){if(url===checkout.href){const r=spawnSync('python3',[fileURLToPath(checkoutScript),'--source'],{encoding:'utf8',maxBuffer:4e6});if(r.status!==0)throw Error(r.stderr);return {format:'module',source:stripTypeScriptTypes(r.stdout,{mode:'transform'}),shortCircuit:true};}if(url===owner.href){const r=spawnSync('python3',[fileURLToPath(script),'--source'],{encoding:'utf8',maxBuffer:4e6});if(r.status!==0)throw Error(r.stderr);return {format:'module',source:stripTypeScriptTypes(r.stdout,{mode:'transform'}),shortCircuit:true};}if(url.includes('playground-request/')&&decodeURI(url).endsWith('/🟦️.ts')){const zip=new URL('./🗑️generated/playground-request-current-base.zip',import.meta.url),r=spawnSync('unzip',['-p',fileURLToPath(zip),'peer/6fe6f229ffa3da1c41cd96a536cfbd96bd52499144c91e058b96391217cc79fe'],{encoding:'utf8'});if(r.status!==0)throw Error('Missing coordinator parser capture');const s=r.stdout;if(createHash('sha256').update(s).digest('hex')!=='6fe6f229ffa3da1c41cd96a536cfbd96bd52499144c91e058b96391217cc79fe')throw Error('Parser capture mismatch');return {format:'module',source:stripTypeScriptTypes(s,{mode:'transform'}),shortCircuit:true};}return next(url,ctx);}});
const {withOwnedPlaygroundStageV1,requireOwnedPlaygroundStageV1,withOwnedPlaygroundPreparedCutV1,withOwnedGuardedPlaygroundPreparedCutV1}=await import(owner.href);
const {STAGE_RUN_PROTOCOL_V1}=await import(base+'🏗️build/🚉️land/🎭️stage-run/🟦️.ts');
const {createNativeBuildCallerCapabilitiesV1}=await import(base+'🏗️build/📥️caller/🟦️.ts');
const {createScriptProcessEnvelope,withScriptProcessEnvelope,withScriptInvocationSignalV1,createIssuedResourceControlV1}=await import('../../../../../../../🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts');
const sha=s=>createHash('sha256').update(s).digest('hex');
test('valid original control cannot use foreign workspace or forged stage',async()=>{
 const dir=await mkdtemp(join(tmpdir(),'pb-')),root=join(dir,'live'),foreign=join(dir,'foreign'),stage=join(dir,'stage');
 try{
  await mkdir(join(root,'src'),{recursive:true});await mkdir(foreign);await mkdir(join(stage,'tree','src'),{recursive:true});
  await writeFile(join(root,'src','a'),'base');await writeFile(join(stage,'tree','src','a'),'changed');await writeFile(join(stage,'stage.json'),JSON.stringify({version:1,id:'stage',lane:'agent',title:'test',bases:{'src/a':sha('base')},deletes:[]}));
  const argv=['dev','playground','draw','react','prototype','--source-cut'],caps=createNativeBuildCallerCapabilitiesV1(root,argv,'nx',{SEMIO_BUILD_MODE:'prototype'});
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:'test:stage-binding',maximumElapsedMilliseconds:10000},caps,Date.now()),async invocation=>{
   const control=createIssuedResourceControlV1(invocation,'test:stage-binding',0);
   assert.throws(()=>requireOwnedPlaygroundStageV1(root,invocation,argv,control,{version:1}));
   await assert.rejects(withOwnedPlaygroundPreparedCutV1(foreign,invocation,argv,async()=>assert.fail(),async()=>assert.fail()));
   const request={root,directory:stage,files:[],language:'en',environment:{}};
   await withOwnedPlaygroundStageV1(root,invocation,argv,control,request,{journal:null,overlayBase:join(dir,'overlay'),rule:{...STAGE_RUN_PROTOCOL_V1,maximumOverlayCharacters:512}},async token=>{
    requireOwnedPlaygroundStageV1(root,invocation,argv,control,token);
    assert.throws(()=>requireOwnedPlaygroundStageV1(foreign,invocation,argv,control,token));
    assert.throws(()=>requireOwnedPlaygroundStageV1(root,invocation,argv,control,{version:1}));
    await withScriptInvocationSignalV1(invocation,new AbortController().signal,async other=>{const foreignControl=createIssuedResourceControlV1(other,'foreign-stage',0);assert.throws(()=>requireOwnedPlaygroundStageV1(root,other,argv,foreignControl,token));});
   });
  });
 }finally{await rm(dir,{recursive:true,force:true});}
});


test('captured stage bytes reach a scoped held candidate; forged preparation cannot issue a cut',async()=>{
 const dir=await mkdtemp(join(tmpdir(),'pc-')),root=join(dir,'live'),stage=join(dir,'stage');
 try{
  await mkdir(join(root,'src'),{recursive:true});await mkdir(join(stage,'tree','src'),{recursive:true});
  await writeFile(join(root,'src/a'),'base');await writeFile(join(stage,'tree/src/a'),'changed');await writeFile(join(stage,'tree/src/new'),'added');
  await writeFile(join(stage,'stage.json'),JSON.stringify({version:1,id:'stage',lane:'agent',title:'test',bases:{'src/a':sha('base'),'src/new':null},deletes:[]}));
  const argv=['dev','playground','draw','react','prototype','--source-cut'],caps=createNativeBuildCallerCapabilitiesV1(root,argv,'nx',{SEMIO_BUILD_MODE:'prototype'});let observed=false;
  await assert.rejects(withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:'test:stage-candidate',maximumElapsedMilliseconds:10000},caps,Date.now()),async invocation=>{
   const control=createIssuedResourceControlV1(invocation,'test:stage-candidate',0),request={root,directory:stage,files:[],language:'en',environment:{}};
   await withOwnedPlaygroundStageV1(root,invocation,argv,control,request,{journal:null,overlayBase:join(dir,'overlay'),rule:{...STAGE_RUN_PROTOCOL_V1,maximumOverlayCharacters:512}},async token=>{
    await withOwnedGuardedPlaygroundPreparedCutV1(root,invocation,argv,control,token,async(phase,candidate,capture)=>{
     assert.equal(await readFile(join(candidate.root,'src/a'),'utf8'),'changed');assert.equal(await readFile(join(candidate.root,'src/new'),'utf8'),'added');
     assert.equal(await readFile(join(root,'src/a'),'utf8'),'base');observed=true;
     return capture([],{},phase);
    },async()=>assert.fail('forged batch entered body'));
   });
  }),/pending preparation batch/i);
  assert.equal(observed,true);
 }finally{await rm(dir,{recursive:true,force:true});}
});

test('genuine prepared Cargo batch receives the held staged source cut',async()=>{
 const dir=await mkdtemp(join(tmpdir(),'pa-')),root=join(dir,'live'),stage=join(dir,'stage'),cache=join(dir,'cache'),leases=join(dir,'leases');
 try{
  await mkdir(join(root,'kernel'),{recursive:true});await mkdir(join(stage,'tree','kernel'),{recursive:true});await mkdir(cache);await mkdir(leases);
  await writeFile(join(root,'Cargo.toml'),'[workspace]\nresolver="2"\nmembers=["kernel"]\n[workspace.metadata.semio.repository]\nschema-version=1\nexclude-patterns=[]\nowner-manifests=["*/Cargo.toml"]\nmember-manifests=["kernel/Cargo.toml"]\n');
  await writeFile(join(root,'Cargo.lock'),'version = 4\n');await writeFile(join(root,'kernel/Cargo.toml'),'[package]\nname="held"\nversion="0.1.0"\n[lib]\npath="lib.rs"\n');
  await writeFile(join(root,'kernel/lib.rs'),'pub fn base() {}\n');await writeFile(join(stage,'tree/kernel/lib.rs'),'pub fn staged() {}\n');
  await writeFile(join(stage,'stage.json'),JSON.stringify({version:1,id:'stage',lane:'agent',title:'test',bases:{'kernel/lib.rs':sha('pub fn base() {}\n')},deletes:[]}));
  const policy=join(root,'🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching');await mkdir(policy,{recursive:true});await writeFile(join(policy,'🔣️policy.json'),JSON.stringify({generatedDirectories:[]}));
  const {nativeCallerPhaseV1}=await import(base+'⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts');
  const {cargoPreparationControlV1}=await import(base+'⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts');
  const {withPreparedCargoDependencyBatchV1}=await import(base+'🗂️workspaces/🦀️cargo/🛠️preparation/🟦️.ts');
  const argv=['dev','playground','draw','react','prototype','--source-cut'],caps=createNativeBuildCallerCapabilitiesV1(root,argv,'nx',{SEMIO_BUILD_MODE:'prototype'});let observed=false;
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:'test:stage-batch',maximumElapsedMilliseconds:20000},caps,Date.now()),async invocation=>{
   const control=createIssuedResourceControlV1(invocation,'test:stage-batch',0),request={root,directory:stage,files:[],language:'en',environment:{}};
   await withOwnedPlaygroundStageV1(root,invocation,argv,control,request,{journal:null,overlayBase:join(dir,'overlay'),rule:{...STAGE_RUN_PROTOCOL_V1,maximumOverlayCharacters:512}},async token=>{
    await withOwnedGuardedPlaygroundPreparedCutV1(root,invocation,argv,control,token,async(phaseControl,candidate,capture)=>{
     const phase=nativeCallerPhaseV1(invocation,root,phaseControl),storage={version:1,directory:cache,leaseDirectory:leases,program:join(root,'program.ts')};
     return withPreparedCargoDependencyBatchV1(storage,root,[{manifest:'Cargo.toml',packages:['held']}],phase.leaseControl,async()=>{},async()=> 'cargo fixture',cargoPreparationControlV1(phase),async(held,batch)=>{await capture(held,batch,phase.leaseControl);return candidate.digest;});
    },async(cut,_control,digest)=>{assert.equal(cut.sourceDigest,digest);assert.equal(await readFile(join(cut.sourceRoot,'kernel/lib.rs'),'utf8'),'pub fn staged() {}\n');observed=true;});
   });
  });
  assert.equal(observed,true);
 }finally{await rm(dir,{recursive:true,force:true});}
});
