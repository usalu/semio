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
const parsedPeer=readFileSync(join(generated,"gd-parser.ts"),"utf8");
const sha=value=>createHash("sha256").update(value).digest("hex");
const birthSchema=new URL("🎛️commands/🛠️dev/🌱️birth/🧬️schema/🔣️.json",library);
const birthSchemaBody=readFileSync(join(generated,"gd-schema.json"),"utf8");
const rendererContract=new URL("🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/📸️prepared/📋️contract/🟦️.ts",framework);
const componentPlan=new URL("🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🟦️.ts",framework);
const overlayShort=new URL("🎛️commands/🛠️dev/📸️cut/🪟️overlay/📏️short/🟦️.ts",library);
const overlayShortBody=readFileSync(overlayShort,"utf8").replace("waitForSourceOverlaySpaceV1(charge,floor,control,", "waitForSourceOverlaySpaceV1(charge,0,control,");
const componentFixture=`import {join} from 'node:path'; export function componentSnapshotPlanV1(origin,root,ids,mode){return {passes:[{manifest:join(origin,'Cargo.toml'),packages:[{name:'pinned',manifest:join(origin,'kernel/Cargo.toml')}]}]};} export function independentComponentSelectionsV1(ids,select){return [...ids].map(id=>new Set([id]));}`;
const replacements = new Map([
 [fileURLToPath(rendererContract),"export const preparedRendererRequestV1=()=>false; export const preparedRendererCargoSelectionsV1=()=>[];"],
 [fileURLToPath(overlayShort),overlayShortBody], [fileURLToPath(componentPlan),componentFixture],
 [fileURLToPath(owner),readFileSync(join(generated,"gd-owner.ts"),"utf8")], [fileURLToPath(parser),parsedPeer],
 [fileURLToPath(checkout),readFileSync(join(generated,"gcv.ts"),"utf8")], [fileURLToPath(landPath),readFileSync(join(generated,"gl.ts"),"utf8")],
]);
const devRoot=new URL("🎛️commands/🛠️dev/🟦️.ts",library);
const preparedDriver=new URL("🎛️commands/🛠️dev/🎮️playground/📸️prepared/🟦️.ts",library);
const serveModule=new URL("🎛️commands/🛠️dev/🎮️playground/🟦️.ts",library);
const compilerRuntime=new URL("🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🟦️.ts",library);
const cutFlag=new URL("🎛️commands/🛠️dev/🌱️birth/📸️cut-flag/🟦️.ts",library);
replacements.set(fileURLToPath(cutFlag),readFileSync(join(generated,"gflag.ts"),"utf8"));
replacements.set(fileURLToPath(devRoot),readFileSync(join(generated,"gd-dev.ts"),"utf8"));
replacements.set(fileURLToPath(preparedDriver),readFileSync(join(generated,"gd-driver.ts"),"utf8"));
replacements.set(fileURLToPath(compilerRuntime),"export async function withRepositoryCompilerRuntimeEntriesV1(_root,_invocation,_control,body){return await body();} export const withRepositoryRuntimeEntriesV1=withRepositoryCompilerRuntimeEntriesV1,withRepositoryReportRuntimeEntriesV1=withRepositoryCompilerRuntimeEntriesV1;");
replacements.set(fileURLToPath(serveModule),"export async function retainedPlaygroundCatalogRootV1(root){return globalThis.__guardedCatalogProbe(root)}; export async function ensurePlaygroundCatalogV1(){throw Error(\"unexpected live catalog\")}; export async function reactPlaygroundGeneratedArgumentsV1(){throw Error(\"unexpected live generation\")}");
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

test('real root DevScript dispatch retains the pinned candidate until the build boundary',async()=>{
 const folder=await mkdtemp(join(generated,'gr-')),workspace=join(folder,'workspace'),stage=join(folder,'stage');
 let reached=0;
 try{
  await mkdir(join(workspace,'kernel'),{recursive:true});await mkdir(join(workspace,'node_modules'));
  const live='[package]\nname="base"\nversion="0.1.0"\n',selected=live.replace('base','pinned');
  await writeFile(join(workspace,'Cargo.toml'),'[workspace]\nresolver="2"\nmembers=["kernel"]\n');
  await writeFile(join(workspace,'Cargo.lock'),'version = 4\n');
  await writeFile(join(workspace,'kernel/Cargo.toml'),live);
  const policy=join(workspace,'🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching');
  await mkdir(policy,{recursive:true});await writeFile(join(policy,'🔣️policy.json'),JSON.stringify({generatedDirectories:[]}));
  landCheckoutV1(workspace,stage,['kernel/Cargo.toml'],{lane:'agent',title:'Guarded root fixture'},workspace);
  await writeFile(join(stage,'tree/kernel/Cargo.toml'),selected);
  const digest=landStageGenerationV1(workspace,stage,undefined).digest;
  const argv=['dev','playground','draw','react','prototype','--guarded-stage',stage,'--guarded-stage-digest',digest,'--source-cut'];
  const capabilities=createNativeBuildCallerCapabilitiesV1(workspace,argv,'nx',{SEMIO_BUILD_MODE:'prototype'});
  globalThis.__guardedCatalogProbe=async root=>{
   reached++;assert.notEqual(root,workspace);
   assert.equal(await readFile(join(root,'kernel/Cargo.toml'),'utf8'),selected);
   assert.equal(await readFile(join(workspace,'kernel/Cargo.toml'),'utf8'),live);
   assert.equal((await verifyCheckoutSnapshotV1(root,{strictLinks:true,immutableFiles:true})).ok,true);
   throw Error('fixture build boundary reached');
  };
  const {DevScript}=await import(devRoot.href);
  await writeFile(join(stage,'tree/kernel/Cargo.toml'),'changed after pin');
  await assert.rejects(withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:'guarded-stale',maximumElapsedMilliseconds:30000},capabilities,Date.now()),async invocation=>{
   await new DevScript(workspace,workspace,invocation).run(argv.slice(1));
  }),/pinned digest/);
  assert.equal(reached,0);
  await writeFile(join(stage,'tree/kernel/Cargo.toml'),selected);
  await assert.rejects(withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:'guarded-root',maximumElapsedMilliseconds:30000},capabilities,Date.now()),async invocation=>{
   await new DevScript(workspace,workspace,invocation).run(argv.slice(1));
  }),/fixture build boundary reached/);
  assert.equal(reached,1);
 }finally{
  delete globalThis.__guardedCatalogProbe;
  const base=checkoutSnapshotShortBaseV1(workspace);
  for(const id of await readdir(base).catch(()=>[])){
   const root=join(base,id),receipt=await readFile(join(root,checkoutSnapshotProtocolV1().receiptName),'utf8').catch(()=>'{}');
   if(JSON.parse(receipt).origin===workspace)await retireCheckoutSnapshotV1({workspace,id});
  }
  await rm(folder,{recursive:true,force:true});
 }
},30000);

