import { stageCargoIngressV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🦀️cargo/🟦️.ts";
import assert from "node:assert/strict";
import { lstat,mkdir,mkdtemp,readFile,rename,rm,writeFile } from "node:fs/promises";
import { basename,dirname,isAbsolute,join,resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { landChangesetV1,landClosureIdentityV1,landStageReceiptV1,landStageWriteV1,readLandPolicyV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import { prepareFrozenWorkspaceLockV1 } from "./bim-frozen-lock.ts";
import { stageLockBatchV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🔒️lock/🟦️.ts";
import { withStageOverlayV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🟦️.ts";
import { readCheckoutSnapshotTableV1,withCheckoutSnapshotV1,withVerifiedCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { bimCandidateLedgerV1,publishBimCandidateReceiptV1,restoreCandidateDependencyLinksV1 } from "./bim-candidate-ledger.ts";
import { landLiveBytesV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/📖️live-read/🟦️.ts";
import { compileJsonSchemaSubset } from "../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import reviewSchema from "./bim-source-layer-review.schema.json";

const digest=/^[a-f0-9]{64}$/u;
type Source=Readonly<{origin:string;root:string;digest:string}>;
type DependencyMode="cargo"|undefined;
type Layer=Readonly<{parent:Source;stages:readonly string[];locks:string;signal:AbortSignal;environment:NodeJS.ProcessEnv;dependencyMode?:DependencyMode}>;
type Closed=Readonly<{parentDigest:string;closure:string;receipt:string}>;
type Ports=NonNullable<Parameters<typeof stageLockBatchV1>[1]>;
type Snapshot=Parameters<Parameters<typeof withCheckoutSnapshotV1>[1]>[0];
const generated=fileURLToPath(new URL("./🗑️generated/",import.meta.url));
const dependencies=new Set(["Cargo.toml","Cargo.lock","config.toml","package.json","pnpm-lock.yaml","bun.lock","bun.lockb","package-lock.json","yarn.lock"]);

function underParent<T>(parent:Source,signal:AbortSignal,body:(root:string)=>Promise<T>):Promise<T> {
  return withVerifiedCheckoutSnapshotV1({workspace:parent.origin,digest:parent.digest,signal,immutableFiles:true},async held=>{
    assert.equal(held.root,parent.root,"The sealed parent BIM source differs from its pin");
    return body(held.root);
  });
}

type Review=Readonly<{changes:readonly ReviewRow[];dependencyMode?:DependencyMode}>;
type ReviewRow=Readonly<{stage:"guest"|"host";path:string;before:string|null;after:string;source?:"live"|"object"}>;
const groups=["guest","host"] as const;
const validateReview=compileJsonSchemaSubset(reviewSchema);
const sha=(value:Uint8Array)=>Bun.SHA256.hash(value,"hex");

function permittedSource(path:string,mode:DependencyMode):boolean {
  const parts=path.split("/");
  return !isAbsolute(path)&&!/[\\:\0]/u.test(path)&&parts.every(part=>part&&part!==".."&&part!==".")&&
    (!dependencies.has(basename(path))||(mode==="cargo"&&basename(path)==="Cargo.toml"))&&!parts.includes(".cargo");
}

function optionalSource(root:string,path:string):string|null {
  try {return sha(landLiveBytesV1(join(root,path)));}catch(error){
    if((error as NodeJS.ErrnoException).code==="ENOENT")return null;
    throw error;
  }
}

async function prepareAt(root:string,live:string,output:string,input:unknown,signal:AbortSignal,objects?:string){
  assert.deepEqual(validateReview.validate(input),[],"Invalid BIM source layer review");
  const {changes,dependencyMode}=input as Review,seen=new Set<string>();
  for(const entry of changes){
    assert.ok(permittedSource(entry.path,dependencyMode)&&!seen.has(entry.path)&&entry.before!==entry.after,"Invalid or duplicate BIM layer source "+entry.path);
    seen.add(entry.path);
  }
  const manifests=changes.filter(entry=>basename(entry.path)==="Cargo.toml");
  const included=new Map<string,readonly ReviewRow[]>(groups.map(group=>[group,changes.filter(entry=>entry.stage===group&&basename(entry.path)!=="Cargo.toml")]));
  if(dependencyMode==="cargo"){
    for(const [group,rows]of included)if(!rows.length)included.delete(group);
    assert.ok(manifests.length&&included.size,"A Cargo layer requires a reviewed manifest and source changes");
    included.set("manifests",manifests);
  }else assert.ok([...included.values()].every(rows=>rows.length),"BIM layer requires guest and host changes");
  const temporary=await mkdtemp(join(dirname(output),"sh-"));
  try {
    for(const [group,entries]of included){
      const directory=join(temporary,group);
      await mkdir(directory);
      await writeFile(join(directory,"stage.json"),JSON.stringify({version:1,id:"sheet-"+group,lane:"agent",
        title:"BIM Sheet Place "+group,bases:{},objects:{},deletes:[]}),{flag:"wx",signal});
      for(const entry of entries){
        signal.throwIfAborted();
        assert.equal(optionalSource(root,entry.path),entry.before,"BIM layer preimage changed at "+entry.path);
        const source=entry.source==="object"?objects:live;
        assert.ok(source,"The reviewed BIM layer object directory is required");
        const bytes=landLiveBytesV1(join(source,entry.source==="object"?entry.after:entry.path));
        assert.equal(sha(bytes),entry.after,"BIM layer postimage changed at "+entry.path);
        landStageWriteV1(root,directory,entry.path,bytes,root);
      }
    }
    const paths=[...included.keys()].map(group=>join(temporary,group)),rows=paths.map(path=>landChangesetV1(path));
    const closure=landClosureIdentityV1(rows);
    for(const [index,path]of paths.entries()){
      const stage=rows[index]!.stage;
      await writeFile(join(path,"stage.json"),JSON.stringify({...stage,closure},null,2)+"\n",{signal});
    }
    signal.throwIfAborted();
    try {await lstat(output);throw Error("The BIM source layer stages already exist");}
    catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;}
    await rename(temporary,output);
    return [...included.keys()].map(group=>join(output,group));
  } finally {await rm(temporary,{recursive:true,force:true});}
}

/** 🪪 Stages both reviewed groups under an exact sealed parent. */
export function prepareBimSourceLayerV1(parent:Source,live:string,output:string,input:unknown,signal:AbortSignal,objects?:string){
  return underParent(parent,signal,root=>prepareAt(root,live,output,input,signal,objects));
}

function stageRequest(root:string,options:Layer){
  return {root,directory:options.locks,files:[],language:"en" as const,environment:options.environment,
    signal:options.signal,resync:true,online:options.dependencyMode==="cargo",notice:console.log};
}

function sourceStages(options:Layer,policy:ReturnType<typeof readLandPolicyV1>) {
  const changes=options.stages.map(path=>landChangesetV1(path,policy));
  const paths=changes.flatMap(change=>change.entries.map(entry=>entry.path));
  assert.ok(paths.every(path=>permittedSource(path,options.dependencyMode)),"The BIM source layer changes a dependency input");
  if(options.dependencyMode==="cargo")assert.ok(paths.some(path=>basename(path)==="Cargo.toml"),"A Cargo layer requires a reviewed manifest");
  return changes;
}

function nativeLockGroup(options:Layer,policy:ReturnType<typeof readLandPolicyV1>){
  const first=landChangesetV1(options.locks,policy),count=first.stage.lockGroup?.count??1;
  const directories=[options.locks,...Array.from({length:count-1},(_,index)=>join(options.locks,"parts",String(index+1)))];
  const locks=[first,...directories.slice(1).map(path=>landChangesetV1(path,policy))];
  assert.ok(locks.every(({stage,entries})=>stage.closure===first.stage.closure&&entries.every(entry=>basename(entry.path)==="Cargo.lock")),
    "The native layer contains an invalid lock slice");
  assert.ok(options.dependencyMode==="cargo"||locks.every(lock=>!lock.entries.length),"A Cargo-neutral source layer must produce no lock edits");
  const receipts=locks.map(landStageReceiptV1);
  const receipt=receipts.length===1?receipts[0]!:sha(new TextEncoder().encode(JSON.stringify(receipts)));
  return {directories,closure:first.stage.closure,receipt};
}

async function closeAt(root:string,options:Layer,ports:Ports):Promise<Closed> {
  const policy=ports.policy??readLandPolicyV1(),changes=sourceStages(options,policy);
  const cargo:Ports["cargo"]=options.dependencyMode==="cargo"?request=>{
    request.signal?.throwIfAborted();
    prepareFrozenWorkspaceLockV1(request.overlay,request.arguments);
    return ports.cargo?ports.cargo(request):stageCargoIngressV1({...request,root:process.cwd()});
  }:undefined;
  const result=await stageLockBatchV1({...stageRequest(root,options),inputs:options.stages},{journal:null,...ports,...(cargo?{cargo}:{})});
  assert.equal(result.status,"passed",result.lines.join("\n"));
  assert.equal(result.stage,options.locks,"The native layer did not issue the requested lock receipt");
  const lock=nativeLockGroup(options,policy),closure=changes[0]?.stage.closure;
  assert.ok(closure&&closure===lock.closure,"The native lock closure differs from the reviewed source");
  return {parentDigest:options.parent.digest,closure,receipt:lock.receipt};
}

/** 🪜 Closes an independent Cargo-neutral source layer against the managed parent. */
export function closeBimSourceLayerV1(options:Layer,ports:Ports={}):Promise<Closed> {
  return underParent(options.parent,options.signal,root=>closeAt(root,options,ports));
}

async function captureAt<T>(root:string,options:Layer,closed:Closed,ports:Ports,body:(snapshot:Snapshot)=>Promise<T>):Promise<T> {
  const policy=ports.policy??readLandPolicyV1(),lock=nativeLockGroup(options,policy);
  sourceStages(options,policy);
  assert.ok(closed.parentDigest===options.parent.digest&&closed.closure===lock.closure&&
    closed.receipt===lock.receipt,"The native source layer receipt differs from the reviewed closure");
  const source=[...options.stages,...lock.directories],table=await readCheckoutSnapshotTableV1(root);
  return withStageOverlayV1({...stageRequest(root,options),directory:options.stages[0]!},{journal:null,...ports},async (overlay,changeset)=>{
    const expected=await bimCandidateLedgerV1(table,changeset,options.signal);
    await restoreCandidateDependencyLinksV1(overlay,table,options.signal);
    return withCheckoutSnapshotV1({workspace:overlay,environment:options.environment,entries:expected.entries,
      signal:options.signal,expectedDigest:expected.digest,omitGeneratedOutputs:true,settle:false,readOnly:true},body);
  },{directories:source});
}

/** 🔏 Applies the independently closed source layer through the native overlay and seals its exact ledger. */
export function withBimCandidateLayerV1<T>(options:Layer,closed:Closed,ports:Ports,body:(snapshot:Snapshot)=>Promise<T>):Promise<T> {
  return underParent(options.parent,options.signal,root=>captureAt(root,options,closed,ports,body));
}

type ReviewedLayer=Omit<Layer,"stages"|"locks">&Readonly<{live:string;work:string;review:unknown;objects?:string}>;

/** ⏳ Keeps one byte-verified parent lease across source preparation, native lock closure and final capture. */
export function withBimReviewedSourceLayerV1<T>(request:ReviewedLayer,ports:Ports,body:(snapshot:Snapshot,closed:Closed)=>Promise<T>):Promise<T> {
  return underParent(request.parent,request.signal,async root=>{
    const {parent,live,work,review,objects,environment,signal}=request;
    const stages=await prepareAt(root,live,join(work,"sources"),review,signal,objects);
    const options={parent,stages,locks:join(work,"locks"),signal,environment,dependencyMode:(review as Review).dependencyMode};
    const closed=await closeAt(root,options,ports);
    return captureAt(root,options,closed,ports,held=>body(held,closed));
  });
}

async function main(){
  const [parentFile,parentPin,reviewFile,reviewPin,output,extra]=process.argv.slice(2);
  assert.ok(!extra&&parentFile&&reviewFile&&output&&parentPin&&reviewPin&&digest.test(parentPin)&&digest.test(reviewPin),
    "Provide the parent BIM receipt and SHA-256, source layer review and SHA-256, and fresh layered receipt path");
  const [parentBytes,reviewBytes]=await Promise.all([readFile(parentFile),readFile(reviewFile)]);
  assert.equal(sha(parentBytes),parentPin,"The parent BIM source receipt changed");
  assert.equal(sha(reviewBytes),reviewPin,"The BIM layer review changed");
  const parent=JSON.parse(parentBytes.toString("utf8"));
  assert.ok(parent.schema==="semio.bim.candidate-source/v1"&&digest.test(parent.digest??"")&&
    [parent.origin,parent.root].every(value=>typeof value==="string"&&isAbsolute(value))&&Array.isArray(parent.followups),
    "Expected a sealed parent BIM source");
  const outputPath=resolve(output),root=resolve(generated);
  assert.equal(dirname(outputPath),root,"BIM layered receipt must be an immediate child of the generated folder");
  try {await lstat(outputPath);throw Error("The BIM layered source receipt already exists");}
  catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;}
  const work=await mkdtemp(join(root,"sh-"));
  let complete=false;
  const controller=new AbortController(),cancel=()=>controller.abort(new Error("BIM source layer cancelled"));
  process.once("SIGINT",cancel);process.once("SIGTERM",cancel);
  try {
    const request={parent,live:process.cwd(),work,review:JSON.parse(reviewBytes.toString("utf8")),objects:join(root,"sheet-objects"),
      signal:controller.signal,environment:{...process.env,SEMIO_LANGUAGE:"en"}};
    const result=await withBimReviewedSourceLayerV1(request,{},async (held,closed)=>({
      ...parent,origin:held.origin,root:held.root,digest:held.digest,files:held.files,links:held.links,
      followups:[...parent.followups,closed.receipt],sourceLayer:{parentReceipt:parentPin,reviewReceipt:reviewPin,...closed},
    }));
    const receipt=await publishBimCandidateReceiptV1(outputPath,result,controller.signal);
    complete=true;
    console.log(JSON.stringify({receipt:outputPath,sha256:receipt,digest:result.digest}));
  } finally {
    process.off("SIGINT",cancel);
    process.off("SIGTERM",cancel);
    if(!complete)await rm(work,{recursive:true,force:true});
  }
}
if(import.meta.main)await main();
