import {constants,type BigIntStats} from "node:fs";
import {lstat,open,opendir,rmdir,unlink} from "node:fs/promises";
import {dirname,join} from "node:path";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {advanceScriptInvocation,checkScriptInvocation,requireIssuedResourceControlInvocationV1,type ScriptInvocation} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {requireNativeStoragePathV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {withRepositoryCacheStoreQueuedMaintenanceV1,withRepositoryCacheStoreMaintenanceTaskV1,requireRepositoryCacheStoreMaintenanceV1,type RepositoryCacheStoreV1} from "../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts";
import {repositoryCacheOrdinaryMaintenanceV1} from "../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts";
import {profileMarkV1} from "../../../../⏱️profile/🟨️.mjs";
import engine from "../../🧬️schema/🔣️.json" with {type:"json"};
import {operation,planSemioProductsResetV1,policy,readSemioProductsResetPlanV1,type Row} from "./plan.ts";

const directory = (facts:BigIntStats) => facts.isDirectory()&&!facts.isSymbolicLink();
const original = (now:BigIntStats,facts:BigIntStats) => now.dev===facts.dev&&now.ino===facts.ino&&now.birthtimeNs===facts.birthtimeNs&&
 now.isDirectory()===facts.isDirectory()&&now.isSymbolicLink()===facts.isSymbolicLink();
const unchanged = (now:BigIntStats,facts:BigIntStats) => original(now,facts)&&now.mode===facts.mode&&now.nlink===facts.nlink&&
 now.size===facts.size&&now.mtimeNs===facts.mtimeNs&&now.ctimeNs===facts.ctimeNs;
const changed = () => Error("Original Semio Products reset tree changed / Ursprünglicher Semio-Produkt-Reset-Baum wurde geändert");
const bounded = () => Error("Bounded Semio Products reset census required / Begrenztes Semio-Produkt-Reset-Inventar erforderlich");

async function retire(scope:string,invocation:ScriptInvocation,phase:ResourceLeaseControl,store:RepositoryCacheStoreV1):Promise<void>{
 const check = () => {
  checkResourceLeaseControl(phase);
  checkScriptInvocation(invocation);
  requireRepositoryCacheStoreMaintenanceV1(store,scope,"products");
 };
 const read = async (path:string) => {
  check();
  const facts=await lstat(path,{bigint:true});
  check();
  return facts;
 };
 const find = async (path:string) => {
  try{return await read(path);}
  catch(error){check();if((error as NodeJS.ErrnoException).code!=="ENOENT") throw error;}
 };
 const root = store.root, rootFacts=await read(root), anchors=new Map([[root,rootFacts]]);
 const base = requireNativeStoragePathV1(root,join(root,engine.definitions.Policy.const.ledgerDirectory));
 if(!directory(rootFacts)) throw changed();
 let current=root;
 for(const part of engine.definitions.Policy.const.ledgerDirectory.split("/")){
  current=join(current,part);
  const facts=await find(current);
  if(facts===undefined) return;
  if(!directory(facts)||facts.dev!==rootFacts.dev) throw changed();
  anchors.set(current,facts);
 }

 const entries: {row:Row;path:string;facts:BigIntStats}[]=[];
 const pending = [...policy.namespaces].reverse().map(name=>({path:name,optional:true}));
 const parents = new Map(anchors);
 const verifyParents = async (path:string) => {
  requireNativeStoragePathV1(root,dirname(path));
  let current=dirname(path);
  for(;;){
   const before=parents.get(current);
   if(before===undefined||!original(await read(current),before)) throw changed();
   if(current===root) break;
   current=dirname(current);
  }
 };
 const progress = async (stage:string) => {
  await advanceScriptInvocation(invocation,stage,"running");
  await phase.yieldContinuation();
  check();
 };
 while(pending.length){
  check();
  const item=pending.pop()!, path=join(base,item.path);
  if(path.length>policy.maximumPath||entries.length>=policy.maximumEntries) throw bounded();
  await verifyParents(path);
  const facts=item.optional?await find(path):await read(path);
  if(facts===undefined) continue;
  if(facts.dev!==rootFacts.dev) throw changed();
  const kind=directory(facts)?((facts.mode&0o200n)===0n?"read-only-directory":"directory"):"leaf";
  entries.push({path,facts,row:{path:item.path,kind}});
  if(kind!=="leaf"){
   parents.set(path,facts);
   const handle=await opendir(path);
   try {
    if(!unchanged(await read(path),facts)) throw changed();
    for(;;){
     check();
     const entry=await handle.read();
     check();
     if(!entry) break;
     if(!entry.name||entry.name==="."||entry.name===".."||/[\/\\:\x00-\x1f\ufffd]/u.test(entry.name)||
      pending.length+entries.length>=policy.maximumEntries) throw bounded();
     pending.push({path:item.path+"/"+entry.name,optional:false});
    }
    if(!unchanged(await read(path),facts)) throw changed();
   } finally { await handle.close(); }
  }
  if(entries.length%policy.continuationEntries===0) await progress("build:reset-semio-inventory");
 }

 const rows=entries.map(entry=>entry.row);
 const {project,worker}=await import("../../../../🕸️graph/🔍️projection/👓️reader/🟦️.ts");
 const response=process.env[worker.productsResetEnvironment]==="1"?
  await project(scope,{version:1,operation,rows},invocation,phase):undefined;
 const plan=response===undefined?planSemioProductsResetV1(rows,check):readSemioProductsResetPlanV1(rows,response.plan,check);
 if(response!==undefined) profileMarkV1("semio.products-reset.native-plan");
 for(const [index,entry] of entries.entries()){
  await verifyParents(entry.path);
  if(!unchanged(await read(entry.path),entry.facts)) throw changed();
  if((index+1)%policy.continuationEntries===0) await progress("build:reset-semio-recheck");
 }
 await store.verify();
 check();

 for(const index of plan.permissions){
  const entry=entries[index]!;
  await verifyParents(entry.path);
  const handle=await open(requireNativeStoragePathV1(root,entry.path),constants.O_RDONLY|(constants.O_NOFOLLOW??0));
  try{
   const now=await handle.stat({bigint:true});
   check();
   if(!unchanged(now,entry.facts)||!directory(now)) throw changed();
   await handle.chmod(Number(now.mode&0o777n)|0o700);
   check();
  } finally { await handle.close(); }
 }
 const {retireOriginalProductsFilesV1,nativeProductsRetirementAvailableV1,maximumNativeRetirementRowsV1}=await import("./retire-files.ts");
 const candidates=[];
 if(nativeProductsRetirementAvailableV1())for(const index of plan.remove){
  check();
  if(candidates.length===maximumNativeRetirementRowsV1)break;
  const entry=entries[index]!;
  if(entry.facts.isFile()&&entry.facts.nlink===1n&&entry.row.path.includes("/")){
   const parent=parents.get(dirname(entry.path));
   if(parent)candidates.push({index,path:entry.row.path,facts:entry.facts,parent});
  }
 }
 const retired=await retireOriginalProductsFilesV1(scope,invocation,phase,store,candidates);
 if(retired.size)await progress("build:reset-semio-native-files");
 let completed=retired.size;
 for(const index of plan.remove){
  if(retired.has(index))continue;
  const entry=entries[index]!;
  await verifyParents(entry.path);
  const now=await read(entry.path);
  if(!original(now,entry.facts)||!directory(now)&&(now.mode!==entry.facts.mode||now.size!==entry.facts.size||now.mtimeNs!==entry.facts.mtimeNs)) throw changed();
  check();
  if(directory(now)) await rmdir(entry.path);
  else await unlink(entry.path);
  check();
  if(++completed%policy.continuationEntries===0) await progress("build:reset-semio-cache");
 }
 await store.verify();
 check();
}

/** ♻️ Queues Semio action-cache retirement against the Original whole Products Store. */
export async function resetSemioProductsV1(root:string,invocation:ScriptInvocation,control:ResourceLeaseControl):Promise<void>{
 requireIssuedResourceControlInvocationV1(control,invocation);
 await withRepositoryCacheStoreQueuedMaintenanceV1(root,"products",invocation,control,repositoryCacheOrdinaryMaintenanceV1(),
  (store,phase)=>withRepositoryCacheStoreMaintenanceTaskV1(store,root,"products",()=>retire(root,invocation,phase,store)));
}
