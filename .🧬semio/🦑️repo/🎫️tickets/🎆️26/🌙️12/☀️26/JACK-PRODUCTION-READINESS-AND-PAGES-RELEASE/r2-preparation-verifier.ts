import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstat,readFile,readdir,realpath} from "node:fs/promises";
import {join,relative,sep} from "node:path";
import {landChangesetV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import {requireCommittedPreparationBatchV1,releaseRunId} from "./release-run-cut";
import {requireNoPublishedPreparationV1} from "./r2-preparation-core";

export const r2StageSha256="f95fc60259c2e03e8df74540dd57162b85cfa99b5e1a72ef39e02903e529419b";
export const r2InventorySha256="e4cb0c39ba444cbf2205e0346008afcb9234ad60a0ca4094233a5d0cbab65045";
const fixed=[
 ["mm","3441bfc6d968f02be01dd2e92d87ae8c65186e422abccda113f1704a6f9e87f1","42197aaffe7ce1793981484a2e3420956fca78ba99913c328aa1578eac9f62d6"],
 ["nn","602d5a51b37777275c80e55b42e0c5eb449f6161a110acc1cd1dd823b4cbebc9","1b1eddfdabdf6f591387b52382b5c76da5f925a2568ccfbaec242e7b44e1da1a"],
 ["mp","7a8b5607ccb8e48ab4681708b679a6dbf8fc266bfb16eb8a5b8f5c1aec83fe41","91439b6b2d7514142548f8ea385e95be05c5a7872d600bbdbd661346f96672c4"],
 ["r2",r2StageSha256,r2InventorySha256],
 ["ne","0ef2448a68fe9900afa06c03b52181e26b7987f7beae939444640dc937033901","64a0aee5a15fa244edea958d131b9accd03ada3b79cf6354a915f4c45e24e042"],
] as const;
const sha=(data:Uint8Array|string)=>createHash("sha256").update(data).digest("hex"),order=(a:string,b:string)=>a<b?-1:a>b?1:0;
type Entry=Readonly<{path:string;op:string;base:string|null;after:string|null}>;
const shape=(rows:readonly Entry[])=>rows.map(({path,op,base,after})=>({path,op,base,after})).sort((a,b)=>order(a.path,b.path));
async function physical(path:string){try{const info=await lstat(path);assert(info.isFile()&&!info.isSymbolicLink(),path);return await readFile(path)}catch(e){if((e as NodeJS.ErrnoException).code==="ENOENT")return null;throw e}}
/** 🧩 Reads every original stage and the compact r2 candidate under their frozen manifest and inventory pins. */
export async function readR2PreparationStagesV1(root:string){
 const ticket=await realpath(import.meta.dirname),generated=join(ticket,"🗑️generated"),stages=[] as {id:string;entries:Entry[]}[];
 assert.equal(await realpath(root),await realpath(join(ticket,"../../../../../../..")));
 for(const [id,manifestPin,inventoryPin] of fixed){
  const dir=join(generated,id),manifest=await readFile(join(dir,"stage.json"));assert.equal(sha(manifest),manifestPin,id);const meta=JSON.parse(manifest.toString());assert.equal(meta.id,id);
  let rows:[string,string][]=[];
  if(id==="r2"){
   assert.deepEqual(meta.deletes,[]);rows=Object.entries<string>(meta.blobs).sort(([a],[b])=>order(a,b));assert.equal(rows.length,4);
   for(const [path,digest] of rows){const bytes=await physical(join(dir,"blob",digest));assert(bytes&&sha(bytes)===digest,path);const base=meta.bases[path];if(base!==null){const old=await physical(join(dir,"base",base));assert(old&&sha(old)===base,path)}}
  }else{
   const tree=join(dir,"tree");for(const item of await readdir(tree,{recursive:true,withFileTypes:true})){if(item.isDirectory())continue;assert(item.isFile());const file=join(item.parentPath,item.name);rows.push([relative(tree,file).split(sep).join("/"),sha(await readFile(file))])}rows.sort(([a],[b])=>order(a,b));
  }
  assert.equal(sha(JSON.stringify(rows)),inventoryPin,id);
  const entries:Entry[]=id==="r2"?rows.map(([path,after])=>({path,op:"write",base:meta.bases[path],after})):shape(landChangesetV1(dir).entries);
  assert(entries.every(row=>row.base===null||typeof row.base==="string"));stages.push({id,entries:shape(entries)});assert.equal(sha(await readFile(join(dir,"stage.json"))),manifestPin);
 }
 return stages;
}
const command=(root:string,ids:readonly string[],noRebase=false)=>new TextDecoder().decode(Buffer.from(["repo","land","batch","--json",...(noRebase?["--no-rebase"]:[]),...ids.map(id=>join(relative(root,import.meta.dirname),"🗑️generated",id))].join(" ")).subarray(0,200),{stream:true});
async function record(root:string,id:string){assert.match(id,releaseRunId);const dir=join(root,".cache/f/runs",id),recordBytes=await readFile(join(dir,"run.json")),logBytes=await readFile(join(dir,"output.log")),row=JSON.parse(recordBytes.toString());assert.equal(row.id,id);assert(Number.isSafeInteger(row.startedAtMs)&&Number.isSafeInteger(row.finishedAtMs)&&row.startedAtMs<=row.finishedAtMs);return {row,recordBytes,logBytes,recordSha256:sha(recordBytes),logSha256:sha(logBytes)}}
/** 🔏 Authenticates the selected native batch and the physical r2 postimage against all frozen stages. */
export async function verifyR2PreparationSelectionV1(request:Readonly<{root:string;oldRun:string;selectedRun:string}>){
 assert.equal(request.oldRun,"20261229T150327867Z-74312-shonnq");
 const root=await realpath(request.root),stages=await readR2PreparationStagesV1(root),old=await record(root,request.oldRun),adopt=request.oldRun===request.selectedRun,selected=adopt?old:await record(root,request.selectedRun);
 assert.equal(old.row.command,command(root,["mm","nn","mp","r","ne"]));assert.equal(selected.row.state,"finished");assert.equal(selected.row.exitCode,0);
 const expected=stages.map(stage=>({...stage,id:adopt&&stage.id==="r2"?"r":stage.id}));
 if(adopt)assert.equal(old.row.state,"finished");else{assert(["failed","finished"].includes(old.row.state));requireNoPublishedPreparationV1(old.logBytes.toString());assert(old.row.finishedAtMs<=selected.row.startedAtMs);assert.equal(selected.row.command,command(root,["mm","nn","mp","r2","ne"],true))}
 requireCommittedPreparationBatchV1(selected.logBytes.toString(),expected);
 const verifyLive=async()=>{for(const stage of stages)for(const e of stage.entries){const bytes=await physical(join(root,e.path));assert.equal(bytes===null?null:sha(bytes),e.after,"Live postimage differs: "+e.path)}};
 await verifyLive();const againOld=await record(root,request.oldRun),againSelected=adopt?againOld:await record(root,request.selectedRun);assert.equal(againOld.recordSha256,old.recordSha256);assert.equal(againOld.logSha256,old.logSha256);assert.equal(againSelected.recordSha256,selected.recordSha256);assert.equal(againSelected.logSha256,selected.logSha256);assert.deepEqual(await readR2PreparationStagesV1(root),stages);await verifyLive();
 return Object.freeze({schema:"semio.jack.r2-preparation/v1" as const,oldRun:request.oldRun,selectedRun:request.selectedRun,branch:(adopt?"adopt":"replace") as "adopt"|"replace",stageSha256:r2StageSha256,inventorySha256:r2InventorySha256,records:{old:{recordSha256:old.recordSha256,logSha256:old.logSha256},selected:{recordSha256:selected.recordSha256,logSha256:selected.logSha256}}});
}
