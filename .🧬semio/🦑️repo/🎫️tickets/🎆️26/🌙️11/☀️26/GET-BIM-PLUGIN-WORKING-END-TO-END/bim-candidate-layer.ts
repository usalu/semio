import assert from "node:assert/strict";
import { lstat,mkdir,mkdtemp,readFile,rename,rm,writeFile } from "node:fs/promises";
import { basename,dirname,isAbsolute,join,resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { landChangesetV1,landClosureIdentityV1,landStageReceiptV1,landStageWriteV1,readLandPolicyV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import { stageLockBatchV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🔒️lock/🟦️.ts";
import { withStageOverlayV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🟦️.ts";
import { readCheckoutSnapshotTableV1,withCheckoutSnapshotV1,withVerifiedCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { bimCandidateLedgerV1,publishBimCandidateReceiptV1 } from "./bim-candidate-ledger.ts";
import { landLiveBytesV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/📖️live-read/🟦️.ts";
import { compileJsonSchemaSubset } from "../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import reviewSchema from "./bim-source-layer-review.schema.json";

const digest=/^[a-f0-9]{64}$/u;
type Source=Readonly<{origin:string;root:string;digest:string}>;
type Layer=Readonly<{parent:Source;stages:readonly string[];locks:string;signal:AbortSignal;environment:NodeJS.ProcessEnv}>;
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

type ReviewRow=Readonly<{stage:"guest"|"host";path:string;before:string|null;after:string;source?:"live"|"object"}>;
const groups=["guest","host"] as const;
const validateReview=compileJsonSchemaSubset(reviewSchema);
const sha=(value:Uint8Array)=>Bun.SHA256.hash(value,"hex");

function permittedSource(path:string):boolean {
  const parts=path.split("/");
  return !isAbsolute(path)&&!/[\\:\0]/u.test(path)&&parts.every(part=>part&&part!==".."&&part!==".")&&
    !dependencies.has(basename(path))&&!parts.includes(".cargo");
}

function optionalSource(root:string,path:string):string|null {
  try {return sha(landLiveBytesV1(join(root,path)));}catch(error){
    if((error as NodeJS.ErrnoException).code==="ENOENT")return null;
    throw error;
  }
}

async function prepareAt(root:string,live:string,output:string,input:unknown,signal:AbortSignal,objects?:string){
  assert.deepEqual(validateReview.validate(input),[],"Invalid BIM source layer review");
  const {changes}=input as {changes:readonly ReviewRow[]},seen=new Set<string>();
  for(const entry of changes){
    assert.ok(permittedSource(entry.path)&&!seen.has(entry.path)&&entry.before!==entry.after,"Invalid or duplicate BIM layer source "+entry.path);
    seen.add(entry.path);
  }
  assert.ok(groups.every(group=>changes.some(entry=>entry.stage===group)),"BIM layer requires guest and host changes");
  const temporary=await mkdtemp(join(dirname(output),"sh-"));
  try {
    for(const group of groups){
      const directory=join(temporary,group);
      await mkdir(directory);
      await writeFile(join(directory,"stage.json"),JSON.stringify({version:1,id:"sheet-"+group,lane:"agent",
        title:"BIM Sheet Place "+group,bases:{},objects:{},deletes:[]}),{flag:"wx",signal});
      for(const entry of changes.filter(row=>row.stage===group)){
        signal.throwIfAborted();
        assert.equal(optionalSource(root,entry.path),entry.before,"BIM layer preimage changed at "+entry.path);
        const source=entry.source==="object"?objects:live;
        assert.ok(source,"The reviewed BIM layer object directory is required");
        const bytes=landLiveBytesV1(join(source,entry.source==="object"?entry.after:entry.path));
        assert.equal(sha(bytes),entry.after,"BIM layer postimage changed at "+entry.path);
        landStageWriteV1(root,directory,entry.path,bytes,root);
      }
    }
    const paths=groups.map(group=>join(temporary,group)),rows=paths.map(path=>landChangesetV1(path));
    const closure=landClosureIdentityV1(rows);
    for(const [index,path]of paths.entries()){
      const stage=rows[index]!.stage;
      await writeFile(join(path,"stage.json"),JSON.stringify({...stage,closure},null,2)+"\n",{signal});
    }
    signal.throwIfAborted();
    try {await lstat(output);throw Error("The BIM source layer stages already exist");}
    catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;}
    await rename(temporary,output);
    return groups.map(group=>join(output,group));
  } finally {await rm(temporary,{recursive:true,force:true});}
}

/** 🪪 Stages both reviewed groups under an exact sealed parent. */
export function prepareBimSourceLayerV1(parent:Source,live:string,output:string,input:unknown,signal:AbortSignal,objects?:string){
  return underParent(parent,signal,root=>prepareAt(root,live,output,input,signal,objects));
}

function stageRequest(root:string,options:Layer){
  return {root,directory:options.locks,files:[],language:"en" as const,environment:options.environment,
    signal:options.signal,resync:true,notice:console.log};
}

function sourceStages(options:Layer,policy:ReturnType<typeof readLandPolicyV1>) {
  const changes=options.stages.map(path=>landChangesetV1(path,policy));
  assert.ok(changes.every(change=>change.entries.every(entry=>permittedSource(entry.path))),"The BIM source layer changes a dependency input");
  return changes;
}

async function closeAt(root:string,options:Layer,ports:Ports):Promise<Closed> {
  const policy=ports.policy??readLandPolicyV1(),changes=sourceStages(options,policy);
  const result=await stageLockBatchV1({...stageRequest(root,options),inputs:options.stages},{journal:null,...ports});
  assert.equal(result.status,"passed",result.lines.join("\n"));
  assert.equal(result.stage,options.locks,"The native layer did not issue the requested lock receipt");
  const lock=landChangesetV1(options.locks,policy),closure=changes[0]?.stage.closure;
  assert.ok(closure&&closure===lock.stage.closure&&!lock.entries.length,"A Cargo-neutral source layer must produce no lock edits");
  return {parentDigest:options.parent.digest,closure,receipt:landStageReceiptV1(lock)};
}

/** 🪜 Closes an independent Cargo-neutral source layer against the managed parent. */
export function closeBimSourceLayerV1(options:Layer,ports:Ports={}):Promise<Closed> {
  return underParent(options.parent,options.signal,root=>closeAt(root,options,ports));
}

async function captureAt<T>(root:string,options:Layer,closed:Closed,ports:Ports,body:(snapshot:Snapshot)=>Promise<T>):Promise<T> {
  const policy=ports.policy??readLandPolicyV1(),lock=landChangesetV1(options.locks,policy);
  sourceStages(options,policy);
  assert.ok(closed.parentDigest===options.parent.digest&&closed.closure===lock.stage.closure&&
    closed.receipt===landStageReceiptV1(lock)&&!lock.entries.length,"The native source layer receipt differs from the reviewed closure");
  const source=[...options.stages,options.locks],table=await readCheckoutSnapshotTableV1(root);
  return withStageOverlayV1({...stageRequest(root,options),directory:options.stages[0]!},{journal:null,...ports},async (overlay,changeset)=>{
    const expected=await bimCandidateLedgerV1(table,changeset,options.signal);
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
    const options={parent,stages,locks:join(work,"locks"),signal,environment};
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
