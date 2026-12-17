import assert from "node:assert/strict";
import { execFile, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdirSync, writeFileSync, readFileSync } from "node:fs";
import { mkdtemp, mkdir, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";
import { test } from "bun:test";

const framework = new URL("../../../../../../../🧰️framework/", import.meta.url);
const library = new URL("🛍️products/🦑️repo/🔨️modules/📚️library/", framework);
const owner = new URL("🎛️commands/🛠️dev/📸️cut/🟦️.ts", library);
const parser = new URL("🎛️commands/🛠️dev/🌱️birth/📨️playground-request/🟦️.ts", library);
const checkout = new URL("🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts", framework);
const landPath = new URL("🏗️build/🚉️land/🟦️.ts", library);
const generator = fileURLToPath(new URL("./stage-playground-pinned-generation-dec12.py", import.meta.url));
const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
const parsedPeer = spawnSync("python3",[fileURLToPath(new URL("./guarded-request-patch.py",import.meta.url)),"--parser"],{encoding:"utf8"}).stdout;
const sha = value => createHash("sha256").update(value).digest("hex");

const body = key => {
    const options = process.env.DRAW_PINNED_GENERATION_PEER === "1" ? [key, "--peer"] : [key];
    const result = spawnSync(process.env.DRAW_PYTHON ?? "python3", [generator, ...options], { encoding: "utf8" });
    if (result.status !== 0) throw new Error(result.stderr);
    return result.stdout;
};
const contract = body("schema");
const birthSchema=new URL("🎛️commands/🛠️dev/🌱️birth/🧬️schema/🔣️.json",library);
const birthSchemaBody=spawnSync("python3",[fileURLToPath(new URL("./guarded-request-patch.py",import.meta.url)),"--schema"],{encoding:"utf8"}).stdout;
const rendererContract=new URL("🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/📸️prepared/📋️contract/🟦️.ts",framework);
const componentPlan=new URL("🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🟦️.ts",framework);
const overlayShort=new URL("🎛️commands/🛠️dev/📸️cut/🪟️overlay/📏️short/🟦️.ts",library);
const overlayShortBody=readFileSync(overlayShort,"utf8").replace("waitForSourceOverlaySpaceV1(charge,floor,control,", "waitForSourceOverlaySpaceV1(charge,0,control,");
const componentFixture=`import {join} from 'node:path'; export function componentSnapshotPlanV1(origin,root,ids,mode){return {passes:[{manifest:join(origin,'Cargo.toml'),packages:[{name:'pinned',manifest:join(origin,'kernel/Cargo.toml')}]}]};} export function independentComponentSelectionsV1(ids,select){return [...ids].map(id=>new Set([id]));}`;
const replacements = new Map([
    [fileURLToPath(rendererContract),"export const preparedRendererRequestV1=()=>false; export const preparedRendererCargoSelectionsV1=()=>[];"], [fileURLToPath(overlayShort),overlayShortBody], [fileURLToPath(componentPlan),componentFixture], [fileURLToPath(owner), spawnSync("python3",[fileURLToPath(new URL("./guarded-driver-patch.py",import.meta.url)),"--owner"],{encoding:"utf8"}).stdout], [fileURLToPath(parser), parsedPeer],
    [fileURLToPath(checkout), body("checkout")],
    [fileURLToPath(landPath), body("land").replace(
        'import schema from "./🧬️schema/🔣️.json" with {type:"json"};', "const schema = " + contract + ";",
    )],
]);
Bun.plugin({
    name: "Guarded playground owner",
    setup(builder) {
        builder.onLoad({filter:new RegExp("^"+RegExp.escape(fileURLToPath(birthSchema))+"$","u")},()=>({contents:"export default "+birthSchemaBody,loader:"js"}));
        for (const [path, contents] of replacements)
            builder.onLoad({ filter: new RegExp("^" + RegExp.escape(path) + "$", "u") }, () => ({ contents, loader: "ts" }));
    },
});
const { withGuardedPlaygroundPreparationOverlayV1 } = await import(owner.href);
const { checkoutSnapshotProtocolV1, requireCheckoutSnapshotRootV1, retireCheckoutSnapshotV1,
    verifyCheckoutSnapshotV1, withGuardedCheckoutEditsV1 } = await import(checkout.href);
const { checkoutSnapshotShortBaseV1 } = await import(new URL("🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🏠️short-base/🟦️.ts", framework).href);
const { landCheckoutV1, landStageGenerationV1, withLandStageWriterV1 } = await import(landPath.href);
const { createNativeBuildCallerCapabilitiesV1 } = await import(new URL("🏗️build/📥️caller/🟦️.ts", library).href);
const { createScriptProcessEnvelope, withScriptProcessEnvelope, createIssuedResourceControlV1 } = await import(
    new URL("🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts", framework).href
);
const { nativeCallerPhaseV1 } = await import(new URL("⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts", library).href);
const { cargoPreparationControlV1 } = await import(new URL("⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts", library).href);
const { withPreparedCargoDependencyBatchV1, requireHeldCargoPreparationV1 } = await import(new URL("🗂️workspaces/🦀️cargo/🛠️preparation/🟦️.ts", library).href);


const {createRetainedCargoPreparationBridgeV1}=await import(new URL("🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🟦️.ts",library).href);
const {prepareComponentCutSealV1,sealPreparedComponentCutV1,requirePreparedComponentCutV1}=await import(new URL("🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/✅️held/🟦️.ts",framework).href);

test("guarded stage reaches real overlay, Cargo batch and component seal",async()=>{
 const folder=await mkdtemp(join(generated,"gd-")),workspace=join(folder,"workspace"),stage=join(folder,"stage");
 const storage={version:1,directory:join(folder,"cache"),leaseDirectory:join(folder,"leases"),program:join(folder,"program.ts")};
 const manifest='[package]\nname="base"\nversion="0.1.0"\n[lib]\npath="lib.rs"\n',selected=manifest.replace('name="base"','name="pinned"');
 const liveLock='version = 4\n\n[[package]]\nname = "base"\nversion = "0.1.0"\n',lock=liveLock.replace('name = "base"','name = "pinned"');
 try{
  await mkdir(join(workspace,"kernel"),{recursive:true});await mkdir(join(workspace,"node_modules"));await mkdir(storage.directory);await mkdir(storage.leaseDirectory);
  await writeFile(join(workspace,"Cargo.toml"),'[workspace]\nresolver="2"\nmembers=["kernel"]\n[workspace.metadata.semio.repository]\nschema-version=1\nexclude-patterns=[]\nowner-manifests=["*/Cargo.toml"]\nmember-manifests=["kernel/Cargo.toml"]\n');
  await writeFile(join(workspace,"Cargo.lock"),liveLock);await writeFile(join(workspace,"kernel/Cargo.toml"),manifest);await writeFile(join(workspace,"kernel/lib.rs"),"pub fn base() {}\n");
  const policy=join(workspace,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching");await mkdir(policy,{recursive:true});await writeFile(join(policy,"🔣️policy.json"),JSON.stringify({generatedDirectories:[]}));
  landCheckoutV1(workspace,stage,["kernel/Cargo.toml","Cargo.lock"],{lane:"agent",title:"Guarded"},workspace);
  await writeFile(join(stage,"tree/Cargo.lock"),lock);await writeFile(join(stage,"tree/kernel/Cargo.toml"),selected);const digest=landStageGenerationV1(workspace,stage,undefined).digest;
  const argv=["dev","playground","draw","react","prototype","--guarded-stage",stage,"--guarded-stage-digest",digest,"--source-cut"],caps=createNativeBuildCallerCapabilitiesV1(workspace,argv,"nx",{SEMIO_BUILD_MODE:"prototype"});let completed=false;
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"guarded-driver-fixture",maximumElapsedMilliseconds:30000},caps,Date.now()),async invocation=>{
   const control=createIssuedResourceControlV1(invocation,"guarded-driver-fixture",0);
   await withGuardedPlaygroundPreparationOverlayV1(workspace,invocation,argv,control,async(cut,overlay,phaseControl)=>{
    const phase=nativeCallerPhaseV1(invocation,workspace,phaseControl),bridge=createRetainedCargoPreparationBridgeV1(invocation,cut,overlay,phase.leaseControl);
    const pending=await withPreparedCargoDependencyBatchV1(storage,overlay.root,[{manifest:"Cargo.toml",packages:["pinned"]}],phase.leaseControl,async(_args,cwd)=>{assert.equal(cwd,overlay.root);assert.equal(await readFile(join(cwd,"kernel/Cargo.toml"),"utf8"),selected);},async()=>"fixture",cargoPreparationControlV1(phase),async(held,batch)=>prepareComponentCutSealV1(invocation,cut,phase.leaseControl,held,batch,new Set(["draw"]),overlay),bridge);
    const proof=sealPreparedComponentCutV1(pending,invocation,phase.leaseControl,phaseControl);assert.equal(requirePreparedComponentCutV1(proof,invocation,phaseControl).sourceDigest,cut.sourceDigest);completed=true;
   });
  });
  assert.equal(completed,true);assert.equal(await readFile(join(workspace,"Cargo.lock"),"utf8"),liveLock);
 }finally{const base=checkoutSnapshotShortBaseV1(workspace);for(const id of await readdir(base).catch(()=>[])){const root=join(base,id),receipt=await readFile(join(root,checkoutSnapshotProtocolV1().receiptName),"utf8").catch(()=>"{}");if(JSON.parse(receipt).origin===workspace)await retireCheckoutSnapshotV1({workspace,id});}await rm(folder,{recursive:true,force:true});}
},30000);

test('guarded driver enters held worker before live generation and builds Draw before activation',async()=>{
 const ts=(await import('typescript')).default;
 const source=spawnSync('python3',[fileURLToPath(new URL('./guarded-driver-patch.py',import.meta.url)),'--driver'],{encoding:'utf8'}).stdout;
 const tree=ts.createSourceFile('driver.ts',source,ts.ScriptTarget.Latest,true),owner=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==='withPreparedPlaygroundCutChildV1');assert.ok(owner);
 const code=ts.transpileModule(owner.getText(tree).replace('export async function','async function')+';return withPreparedPlaygroundCutChildV1;',{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 let failSingleton=false,singletonBoot=false,variant='draw',builds=0;
 const stages=[],record=event=>stages.push(event),invocation={},control={},leaseControl={},phase={leaseControl},cut={sourceRoot:'/cut',sourceDigest:'a'.repeat(64)},overlay={root:'/overlay'},held=[{}],batch={},pending={},proof={},selection=new Set(['draw']),argv=[];
 const {isAbsolute,relative,sep}=await import('node:path');
 const ports={isAbsolute,join,relative,sep,requireIssuedResourceControlInvocationV1:()=>{},sameWorkspaceCheckoutV1:()=>true,
  rootDevPlaygroundRequestV1:()=>({variant,renderer:'react',profile:'prototype',sourceCut:true,guardedStage:{directory:'/stage',digest:'b'.repeat(64)}}),readOwnedBuildInvocationV1:()=>({buildMode:'prototype',codeRoot:'/code'}),
  preparedRendererRequestV1:()=>false,descriptorEmitterPreparedSelectionV1:()=>undefined,playgroundComponentClosureV1:(_v,mode)=>mode==='boot'&&!singletonBoot?new Set(['boot']):selection,
  withGuardedPlaygroundPreparationOverlayV1:async(_w,_i,_a,_c,body)=>{record('guarded');return body(cut,overlay,control);},
  retainedPlaygroundCatalogRootV1:async()=>'/cut/catalog',componentSnapshotPlanV1:()=>({passes:[{manifest:'/live/Cargo.toml',packages:[{name:'component'}]}]}),
  scriptInvocationEnvironment:()=>({}),repositoryCargoPreparationStorageV1:()=>({}),withRepositoryCargoPreparationV1:(_w,root,_i,_c,_e,body)=>{assert.equal(root,overlay.root);record('prepare');return body({},phase);},
  withPreparedNativeCargoBatchV1:async(_w,_s,_i,_st,_p,body,actual)=>{assert.deepEqual(actual,{cut,overlay});record('batch');return body(held,batch);},
  prepareComponentCutSealV1:async(...args)=>{assert.deepEqual(args,[invocation,cut,leaseControl,held,batch,selection,overlay]);record('pending');return pending;},sealPreparedComponentCutV1:()=>{record('seal');return proof;},requirePreparedComponentCutV1:()=>{},preflightOwnedPlaygroundSourceOverlayV1:async()=>{},SupportScript:class{async runWithPreparedComponentCutV1(){}},repositoryCargoNetworkV1:()=>({}),
  buildComponentClosureV1:async(_w,ids)=>{record('build:'+[...ids].join(','));return {failed:failSingleton&&++builds===(singletonBoot?1:2)?['draw']:[]};},preparedBootCompleteV1:()=>true,publishPreparedFontArtifactV1:async()=>{},publishPreparedPlaygroundActivationV1:async()=>record('activate'),withPreparedComponentDemandV1:(_i,_c,_x,_p,_s,body)=>body({}),withOwnedPlaygroundOverlayChildV1:async()=>({value:{status:0,signal:null}})};
 const run=new Function(...Object.keys(ports),code)(...Object.values(ports));await run('/live',invocation,argv,control,{});
 assert.deepEqual(stages,['guarded','prepare','batch','pending','seal','build:boot','build:draw','activate']);
 stages.length=0;builds=0;failSingleton=true;await assert.rejects(run('/live',invocation,argv,control,{}),/Complete guarded Draw browser driver required/);assert.equal(stages.includes('activate'),false);
 stages.length=0;builds=0;failSingleton=false;singletonBoot=true;variant='s';await run('/live',invocation,argv,control,{});assert.deepEqual(stages,['guarded','prepare','batch','pending','seal','build:draw','activate']);
 stages.length=0;builds=0;failSingleton=true;await assert.rejects(run('/live',invocation,argv,control,{}),/Complete guarded Draw browser driver required/);assert.equal(stages.includes('activate'),false);
});
