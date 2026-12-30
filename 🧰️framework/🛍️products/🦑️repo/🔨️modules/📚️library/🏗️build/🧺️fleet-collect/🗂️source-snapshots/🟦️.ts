import {lstatSync,readdirSync,readlinkSync,realpathSync} from "node:fs";
import {readdir} from "node:fs/promises";
import {spawnSync} from "node:child_process";
import {dlopen,FFIType,ptr} from "bun:ffi";
import {join,resolve,sep} from "node:path";
import snapshotPolicy from "../../📸️snapshot/🔣️.json" with {type:"json"};
import {snapshotMountsV1,snapshotPruneV1,type SnapshotPruneOptionsV1} from "../../📸️snapshot/🪨️lane-store/🟦️.ts";
import {snapshotIncrementalDirectoryV1} from "../../📸️snapshot/🧹️lanes/🗂️names.ts";
import {checkoutSnapshotProtocolV1,pruneCheckoutSnapshotsV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {cacheLedgerV1} from "../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import {formatDiskBytesV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/💽️disk/🟦️.ts";
import type {FleetCollectClassOutcomeV1,FleetCollectItemV1,FleetCollectKeptV1} from "../🟦️.ts";

/** 📏️ What removing a source cut can give back: at least the blocks that belong to it alone, at most all blocks it allocates. `partial` says a folder could not be read, so both figures miss it. */
export type SourceCutSizeV1=Readonly<{atLeast:number;atMost:number;partial:boolean}>;
/** 🔌️ What the class needs from the machine, replaceable by a fixture: where the lanes and checkout cuts lie, every path a process holds open or stands in (`undefined` when that cannot be told), the mounts and the free bytes of the volume. */
export type SourceSnapshotsPortsV1=Readonly<{
 workspace:string;
 environment:Readonly<Record<string,string|undefined>>;
 lanes():Promise<string>;
 cuts():string;
 retired():readonly string[];
 openPaths():readonly string[]|undefined;
 mounts():readonly string[];
 free():number|null;
 size(folder:string,signal:AbortSignal):Promise<SourceCutSizeV1>;
 now():number;
}>;

/** 🔎️ Every path a process of this user holds open, maps or stands in: `/proc/<pid>/{cwd,fd}` on Linux, `lsof` on macOS; `undefined` when the listing cannot be had (Windows, `lsof` missing, ended early or silent), and then nothing may go. */
export function sourceSnapshotOpenPathsV1():readonly string[]|undefined{
 if(process.platform==="win32")return undefined;
 if(process.platform==="linux"){
  let pids:string[];try{pids=readdirSync("/proc").filter(name=>/^\d+$/u.test(name));}catch{return undefined;}
  const link=(path:string):string[]=>{try{return[readlinkSync(path)];}catch{return[];}};
  return pids.flatMap(pid=>{let fds:string[]=[];try{fds=readdirSync(`/proc/${pid}/fd`);}catch{}return[...link(`/proc/${pid}/cwd`),...fds.flatMap(fd=>link(`/proc/${pid}/fd/${fd}`))];});
 }
 const run=spawnSync("lsof",["-n","-P","-w","-F","n"],{encoding:"utf8",timeout:60000,maxBuffer:256*1024*1024});
 if(run.error!==undefined||run.signal!==null||!run.stdout)return undefined;
 return run.stdout.split("\n").filter(line=>line.startsWith("n/")).map(line=>line.slice(1));
}

/** 🧊️ The bytes of one file that no clone, snapshot or other file shares (`ATTR_CMNEXT_PRIVATESIZE` of `getattrlist`); `undefined` where the system cannot say. */
export const sourceCutPrivateBytesV1:(path:string)=>number|undefined=(()=>{
 if(process.platform!=="darwin")return()=>undefined;
 try{
  const library=dlopen("libSystem.B.dylib",{getattrlist:{args:[FFIType.ptr,FFIType.ptr,FFIType.ptr,FFIType.u64,FFIType.u32],returns:FFIType.i32}}),list=new Uint8Array(24),view=new DataView(list.buffer),encoder=new TextEncoder(),out=new Uint8Array(16),answer=new DataView(out.buffer);
  view.setUint16(0,5,true);view.setUint32(20,0x8,true);
  return path=>library.symbols.getattrlist(ptr(encoder.encode(path+"\0")),ptr(list),ptr(out),BigInt(out.length),0x1|0x20)===0&&answer.getUint32(0,true)>=12?Number(answer.getBigInt64(4,true)):undefined;
 }catch{return()=>undefined;}
})();

/** ⚖️ Walks one folder without following links and adds up both figures of {@link SourceCutSizeV1}; a file with another hard link counts nothing in `atLeast`. */
export async function sourceCutSizeV1(folder:string,signal:AbortSignal):Promise<SourceCutSizeV1>{
 let atLeast=0,atMost=0,partial=false,seen=0;
 const stack=[folder];
 while(stack.length){
  const at=stack.pop()!;
  let entries;try{entries=await readdir(at,{withFileTypes:true});}catch{partial=true;continue;}
  for(const entry of entries){
   const path=join(at,entry.name);
   if(entry.isDirectory()){stack.push(path);continue;}
   let stat;try{stat=lstatSync(path);}catch{partial=true;continue;}
   const allocated=(stat.blocks??0)*512;atMost+=allocated;
   if(stat.nlink===1&&allocated>0)atLeast+=Math.min(allocated,sourceCutPrivateBytesV1(path)??0);
   if(++seen%2000===0){signal.throwIfAborted();await new Promise<void>(done=>setImmediate(done));}
  }
 }
 return{atLeast,atMost,partial};
}

const inside=(folder:string,paths:readonly string[]):boolean=>{
 const absolute=resolve(folder);let physical=absolute;try{physical=realpathSync(absolute);}catch{}
 return paths.some(path=>[absolute,physical].some(root=>path===root||path.startsWith(root+sep)));
};
const folders=(base:string):string[]=>{try{return readdirSync(base,{withFileTypes:true}).filter(entry=>entry.isDirectory()).map(entry=>entry.name);}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return[];throw error;}};
const readable=(path:string):boolean=>{try{readdirSync(path);return true;}catch(error){return(error as NodeJS.ErrnoException).code==="ENOENT";}};

/** 🗂️ The class `source-snapshots` of `repo fleet collect`: the two retentions that already exist, of the snapshot lanes (`snapshotPruneV1`) and of the checkout cuts (`pruneCheckoutSnapshotsV1`), asked for on demand. It has no removal of its own and only ever adds reasons to keep: the newest of each kind stay, so does a cut used within the age limit of the ledger area, one with a lease or reader, one a process stands in or holds a file of, one with a mount, and everything when the open files cannot be listed. A dry run changes nothing. A run answers the bytes the volume really gained.
 * @see ../🧪️tests/🗂️source-snapshots/🟦️.ts */
export async function collectSourceSnapshotsV1(ports:SourceSnapshotsPortsV1,input:Readonly<{dryRun:boolean;signal:AbortSignal;advance?(line:string):void}>):Promise<FleetCollectClassOutcomeV1>{
 const age=cacheLedgerV1().areas.find(area=>area.id==="source-snapshots")?.collect?.unusedAgeMs;
 if(typeof age!=="number")return{bytes:0,kept:[{reason:"cut-unknown",count:1,bytes:0}]};
 const lanesBase=await ports.lanes(),cutsBase=ports.cuts(),protocol=checkoutSnapshotProtocolV1(),cutName=new RegExp(`^[a-f0-9]{${protocol.idCharacters}}$`,"u");
 let listing=ports.openPaths(),listed=ports.now();
 const open=():readonly string[]|undefined=>{if(ports.now()-listed>5000){listing=ports.openPaths();listed=ports.now();}return listing;};
 const laneFolders=(name:string)=>[join(lanesBase,name),join(lanesBase,".used",name),join(lanesBase,name+".frozen")];
 const busy=(paths:readonly string[])=>{const now=open();return now===undefined||paths.some(path=>inside(path,now));};
 const mounted=(folder:string)=>ports.mounts().some(mount=>inside(folder,[mount]));
 const isLane=(name:string)=>!name.startsWith(".")&&!name.toLowerCase().endsWith(".frozen")&&!name.endsWith(snapshotPolicy.storage.lockSuffix)&&!name.endsWith(".json")&&!snapshotIncrementalDirectoryV1(name,snapshotPolicy.incremental);
 const lanes=folders(lanesBase).filter(isLane),cuts=folders(cutsBase).filter(name=>cutName.test(name));
 const extra=new Map<string,"cut-in-use"|"cut-mount"|"cut-unknown">();
 for(const id of cuts){
  const folder=join(cutsBase,id),now=open();
  const reason=now===undefined?"cut-unknown":inside(folder,now)?"cut-in-use":mounted(folder)?"cut-mount":!readable(join(cutsBase,protocol.holdersName,id))||lstatSync(join(folder,protocol.receiptName),{throwIfNoEntry:false})===undefined?"cut-unknown":undefined;
  if(reason)extra.set(id,reason);
 }
 const retiredSafe=ports.retired().every(folder=>!busy([folder])&&!mounted(folder));
 const prune=async(dryRun:boolean)=>{
  const why=new Map<string,string>(),gone:string[]=[];
  if(open()===undefined){for(const name of lanes)why.set("s/"+name,"cut-unknown");for(const id of cuts)why.set("c/"+id,"cut-unknown");return{why,gone};}
  const options:SnapshotPruneOptionsV1={signal:input.signal,dryRun,wait:true,recent:snapshotPolicy.storage.recentLanes,recentQuietMs:age,mountPoints:ports.mounts,held:folder=>busy(laneFolders(folder.slice(lanesBase.length+1))),onKept:(name,reason)=>why.set("s/"+name,"cut-"+reason),progress:name=>input.advance?.("source-snapshots:s/"+name)};
  for(const name of await snapshotPruneV1(lanesBase,ports.now(),{...snapshotPolicy,storage:{...snapshotPolicy.storage,keepHours:Infinity,maximumLanes:Number.MAX_SAFE_INTEGER}},options))gone.push("s/"+name);
  input.signal.throwIfAborted();
  if(retiredSafe)for(const id of await pruneCheckoutSnapshotsV1({workspace:ports.workspace,environment:ports.environment,keep:[...extra.keys()],retained:protocol.retained,quietMs:age,maximumTotalBytes:Infinity,minimumFreeBytes:0,dryRun,onKept:(id,reason)=>why.set("c/"+id,extra.get(id)??"cut-"+reason)}))gone.push("c/"+id);
  else for(const id of cuts)why.set("c/"+id,"cut-in-use");
  for(const id of gone)why.delete(id);
  return{why,gone};
 };
 const folderOf=(key:string)=>{const name=key.slice(2);if(key.startsWith("s/"))return join(lanesBase,name);return[cutsBase,...ports.retired()].map(base=>join(base,name)).find(folder=>lstatSync(folder,{throwIfNoEntry:false})!==undefined)??join(cutsBase,name);};
 const plan=await prune(true),sizes=new Map<string,SourceCutSizeV1>();
 for(const key of [...plan.gone,...plan.why.keys()]){input.signal.throwIfAborted();input.advance?.("source-snapshots:size "+key);sizes.set(key,await ports.size(folderOf(key),input.signal));}
 const before=ports.free(),done=input.dryRun?plan:await prune(false),after=input.dryRun?before:ports.free();
 const size=(key:string)=>sizes.get(key)??{atLeast:0,atMost:0,partial:true};
 const items:FleetCollectItemV1[]=done.gone.map(key=>({path:key,bytes:size(key).atLeast,reason:"cut-idle"})).sort((a,b)=>b.bytes-a.bytes);
 const keptRows:FleetCollectItemV1[]=[...done.why].map(([key,reason])=>({path:key,bytes:size(key).atMost,reason})).sort((a,b)=>b.bytes-a.bytes);
 const kept:FleetCollectKeptV1[]=[...new Set(keptRows.map(row=>row.reason))].map(reason=>({reason,count:keptRows.filter(row=>row.reason===reason).length,bytes:keptRows.filter(row=>row.reason===reason).reduce((sum,row)=>sum+row.bytes,0)}));
 const atLeast=done.gone.reduce((sum,key)=>sum+size(key).atLeast,0),atMost=done.gone.reduce((sum,key)=>sum+size(key).atMost,0),partial=done.gone.some(key=>size(key).partial);
 const gained=before===null||after===null?undefined:Math.max(0,after-before);
 const facts:FleetCollectItemV1[]=[{path:`${done.gone.length} of ${lanes.length+cuts.length}: ${formatDiskBytesV1(atLeast)} .. ${formatDiskBytesV1(atMost)}${partial?" + ?":""}`,bytes:atMost,reason:atLeast===0&&atMost>0?"cut-upper-bound":"cut-estimate"}];
 if(!input.dryRun)facts.push({path:gained===undefined?"? -> ?":`${formatDiskBytesV1(before!)} -> ${formatDiskBytesV1(after!)}`,bytes:gained??0,reason:"cut-measured"});
 return{bytes:input.dryRun?atLeast:gained??0,kept,keptItems:[...facts,...keptRows],items};
}
