/** 🧵️ The worker thread of the native snapshot: it lists, scans and hashes the native inputs, so the event loop of the readiness role never does that work. It keeps the listing for `listingMilliseconds` and the hash of every unchanged file between requests.
 * @see ../🟦️.ts */
import {createHash} from "node:crypto";
import {closeSync,constants,fstatSync,openSync,readFileSync,statSync,type BigIntStats} from "node:fs";
import {join} from "node:path";
import {parentPort} from "node:worker_threads";
import {READY_NATIVE_INPUT_POLICY_V1 as policy,readyNativeInputsV1,type ReadyNativeInputsV1} from "../../🟦️.ts";

/** 📨️ One request to the thread: a look at the checkout at `root` that also hashes the `extra` paths. */
export type ReadyNativeRequestV1=Readonly<{id:number;root:string;extra:readonly string[]}>;
/** 📈️ Where a look is. */
export type ReadyNativeProgressV1=Readonly<{phase:"listing"|"hashing";done:number;total:number}>;
/** 📬️ What the thread answers: progress, the finished look, or why it failed. */
export type ReadyNativeAnswerV1=Readonly<{id:number;progress?:ReadyNativeProgressV1;snapshot?:Readonly<{inputs:ReadyNativeInputsV1;hashes:readonly (readonly [string,string])[]}>;failure?:string}>;

const hashes=new Map<string,Readonly<{stamp:string;hash:string}>>();
let listed:Readonly<{atMs:number;root:string;inputs:ReadyNativeInputsV1}>|undefined;
const stamp=(row:BigIntStats)=>[row.dev,row.ino,row.mode,row.size,row.mtimeNs,row.ctimeNs].join(":");

const hashOf=(root:string,path:string):string|undefined=>{
 const absolute=join(root,...path.split("/"));
 let descriptor:number|undefined;
 try{
  const row=statSync(absolute,{bigint:true}),before=stamp(row),cached=hashes.get(absolute);
  if(row.isFile()&&cached?.stamp===before)return cached.hash;
  if(!row.isFile()){hashes.delete(absolute);return undefined;}
  descriptor=openSync(absolute,constants.O_RDONLY|(constants.O_NONBLOCK??0));
  if(before!==stamp(fstatSync(descriptor,{bigint:true}))){hashes.delete(absolute);return undefined;}
  const hash=createHash("sha256").update(readFileSync(descriptor)).digest("hex");
  if(before!==stamp(fstatSync(descriptor,{bigint:true}))||before!==stamp(statSync(absolute,{bigint:true}))){hashes.delete(absolute);return undefined;}
  hashes.set(absolute,{stamp:before,hash});
  return hash;
 }catch{hashes.delete(absolute);return undefined;}
 finally{if(descriptor!==undefined)closeSync(descriptor);}
};

parentPort?.on("message",(request:ReadyNativeRequestV1)=>{
 const{id,root,extra}=request;
 try{
  const progress=(phase:"listing"|"hashing",done:number,total:number)=>parentPort!.postMessage({id,progress:{phase,done,total}});
  const now=Date.now();
  if(listed===undefined||listed.root!==root||now-listed.atMs>=policy.listingMilliseconds){progress("listing",0,0);listed={atMs:now,root,inputs:readyNativeInputsV1(root)};}
  const paths=[...new Set([...extra,...listed.inputs.paths])],found:[string,string][]=[];
  for(const[index,path]of paths.entries()){
   if(index%policy.progressFiles===0)progress("hashing",index,paths.length);
   const hash=hashOf(root,path);
   if(hash!==undefined)found.push([path,hash]);
  }
  parentPort!.postMessage({id,snapshot:{inputs:listed.inputs,hashes:found}});
 }catch(error){parentPort!.postMessage({id,failure:String((error as Error)?.message??error)});}
});
