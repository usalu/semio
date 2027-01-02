import {readLandCheckoutRecordV1,landCheckoutGoneV1,landCheckoutIdentityV1,landCheckoutRecordPathV1} from "../../🚉️land/🏷️checkout/🟦️.ts";
import {formatDiskBytesV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/💽️disk/🟦️.ts";
import {existsSync,readFileSync} from "node:fs";
import{closeSync,constants,lstatSync,openSync,readSync,readdirSync,readlinkSync,renameSync,rmSync,statSync}from"node:fs";
import{open}from"node:fs/promises";
import{homedir}from"node:os";
import{basename,dirname,join,resolve}from"node:path";
import{spawn}from"node:child_process";
import{withArtifactRelativeDirectoryV1,type ArtifactRelativeDirectoryV1}from"../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📁️descriptor/🟦️.ts";
import{MACHINE_STATE_PROTECTION_V1 as PROTECTION,machineStateMarkerClassifyV1}from"../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

export const ORPHAN_STATE_ROOT_POLICY_V1=schema.policy;
const P=ORPHAN_STATE_ROOT_POLICY_V1;
export type OrphanStateRootReasonV1="unproven"|"checkout-present"|"young"|"referenced"|"table-unknown"|"own"|"consumers-unknown"|"linked"|"pointed"|"leased";
export type OrphanStateRootVerdictV1=Readonly<{action:"remove"|"keep";reason:OrphanStateRootReasonV1|"stale"}>;

/** 🧟️ The consumers of a state root that the inventory counted: symbolic links into it, fresh pointers to it, leases that name it; `null` when the place could not be read. */
export type OrphanStateRootConsumersV1=Readonly<{links:number|null;pointers:number|null;leases:number|null}>;
/** 🧟️ The decision table, first matching row wins: the state root this process works in stays, an unreadable process table keeps it, a process that mentions its path keeps it, an unreadable consumer place keeps it, a link, a pointer or a lease that names it keeps it, a write younger than the declared age keeps it, otherwise it is stale. Pure.
 * @see ./🧪️tests/🟦️.ts */
export function orphanStateRootVerdictV1(facts:Readonly<{own:boolean;table:boolean;referenced:boolean;links:number|null;pointers:number|null;leases:number|null;ageMs:number;minimumAgeMilliseconds?:number}>):OrphanStateRootVerdictV1{
 const keep=(reason:OrphanStateRootReasonV1):OrphanStateRootVerdictV1=>({action:"keep",reason});
 if(facts.own)return keep("own");
 if(!facts.table)return keep("table-unknown");
 if(facts.referenced)return keep("referenced");
 if(facts.links===null||facts.pointers===null||facts.leases===null)return keep("consumers-unknown");
 if(facts.links>0)return keep("linked");
 if(facts.pointers>0)return keep("pointed");
 if(facts.leases>0)return keep("leased");
 if(facts.ageMs<(facts.minimumAgeMilliseconds??P.minimumAgeMilliseconds))return keep("young");
 return{action:"remove",reason:"stale"};
}

/** 📏️ The bytes of the files below a root without following links, `undefined` when the entry budget cuts the walk short. */
function treeBytesV1(root:string,budget:number):number|undefined{
 let total=0,left=budget;const stack=[root];
 while(stack.length>0){
  const current=stack.pop()!;let stats;try{stats=lstatSync(current);}catch{continue;}
  if(!stats.isDirectory()){total+=stats.size;continue;}
  try{for(const name of readdirSync(current)){if(left--<=0)return undefined;stack.push(join(current,name));}}catch{}
 }
 return total;
}

/** 🧟️ The newest modification time below a root, down to `depth` levels (`null`: unbounded) and within the entry budget; a walk the budget cut short answers `Infinity` (the root counts as young: what was not seen is never judged old); `0` for an empty root. */
export function newestWriteV1(root:string,budget:number=P.entryBudget,depth:number|null=null):number{
 let newest=0,left=budget;const stack:[string,number][]=[[root,0]];
 while(stack.length>0){
  const[current,level]=stack.pop()!;let stats;try{stats=lstatSync(current);}catch{continue;}
  newest=Math.max(newest,stats.mtimeMs);
  if(!stats.isDirectory()||depth!==null&&level>=depth)continue;
  if(left<=0)return Number.POSITIVE_INFINITY;
  try{for(const name of readdirSync(current)){stack.push([join(current,name),level+1]);left--;}}catch{}
 }
 return newest;
}

export type OrphanStateRootPortsV1=Readonly<{
 bases():readonly Readonly<{base:string;pattern:string;depth:number|null;proof?:boolean;minimumAgeMilliseconds?:number}>[];
 proof?(root:string,base:string):OrphanStateRootProofV1;
 bytes?(root:string):number|undefined;
 roots(base:string):readonly string[];
 commands():Promise<readonly string[]|null>;
 consumers(root:string):OrphanStateRootConsumersV1;
 newestWrite(root:string,depth:number|null):number;
 remove(root:string):void|Promise<void>;
 trash(base:string,prefix:string,minutes:number):readonly string[];
 purge(path:string):void|Promise<void>;
 own():string|undefined;
 now():number;
}>;
export type OrphanStateRootRowV1=Readonly<{root:string;result:"removed"|"kept"|"failed"|"would-remove";reason:string;bytes?:number;ageDays?:number;inventory?:Readonly<{referenced:boolean;links:number|null;pointers:number|null;leases:number|null}>}>;

/** 🪪️ What the records inside a root say: `gone` when every top entry has a known shape and every record names a checkout that is gone or replaced, `present` when one names a checkout that is still there, `unproven` otherwise (no record, an unknown entry, an unreadable record). */
export type OrphanStateRootProofV1="gone"|"present"|"unproven";

/** 🔌️ Whether a checkout at this path may only be unconnected right now: it lies below a place where disks and network volumes are mounted, on a network share or on another drive than the home directory. Such a checkout is never proven gone. Pure. */
export function checkoutMayBeUnmountedV1(root:string,home:string):boolean{
 const drive=(path:string)=>/^([a-z]):/iu.exec(path)?.[1]?.toLowerCase();
 if(drive(root)!==undefined)return drive(root)!==drive(home);
 return root.startsWith("\\\\")||root.startsWith("//")||P.proof.removable.some(place=>root===place||root.startsWith(place+"/"));
}

/** 💾️ The volume of the nearest existing folder above a path, `undefined` when there is none to read or something else stands there. */
function parentVolumeV1(path:string):number|undefined{
 for(let at=dirname(path);;at=dirname(at)){
  try{const row=statSync(at);return row.isDirectory()?row.dev:undefined;}catch(error){if(!missing(error)||dirname(at)===at)return undefined;}
 }
}

/** 🕳️ Whether nothing stands at a path: only the answer "does not exist" counts. A path that may not be read, a disk that does not answer or any other error says nothing and is never absence. */
function absentV1(path:string):boolean{
 try{statSync(path);return false;}catch(error){return missing(error);}
}

/** 🪪️ Whether another folder beside a vanished checkout is that checkout under a new name (the same device and inode); `true` also when the place cannot be read, since nobody can tell then. */
function renamedBesideV1(record:Readonly<{root:string;dev:number;ino:number}>):boolean{
 const parent=dirname(record.root);
 try{return readdirSync(parent,{withFileTypes:true}).some(entry=>entry.isDirectory()&&(()=>{const row=statSync(join(parent,entry.name));return Number(row.dev)===record.dev&&Number(row.ino)===record.ino;})());}catch(error){return!missing(error);}
}

/** 🪪️ Reads the proof of a state directory (`<state base>/<hash of the checkout path>`), whose name cannot be turned back into a path: the record beside it names its checkout. It is gone only when nothing stands at that path any more, no folder beside it is the same checkout under a new name, and the volume it stood on is the one there now; a new checkout at the same path uses the same directory, so it is present. Without a record nothing is proven.
 * @see ../../🚉️land/🏷️checkout/🟦️.ts */
export function machineStateRootProofV1(root:string):OrphanStateRootProofV1{
 const record=readLandCheckoutRecordV1(root);
 if(record===null||checkoutMayBeUnmountedV1(record.root,homedir()))return"unproven";
 if(landCheckoutIdentityV1(record.root)!==null)return"present";
 if(!absentV1(record.root)||parentVolumeV1(record.root)!==record.dev)return"unproven";
 return renamedBesideV1(record)?"present":"gone";
}

/** 🪪️ Reads the proof of a retired lane store: its top entries may only be checkout folders (`<4 hex>`), their records (`<4 hex>.checkout`), the chosen folder `o` of the same shape and the usual markers; every checkout folder needs a record beside it or lane receipts inside it, and every record and receipt must name a checkout that is gone. Gone is never the same as not mounted: a checkout that may only be unconnected proves nothing, a record needs the volume it was made on where the checkout or its nearest existing parent stands, and a receipt needs such a parent to be a folder.
 * @see ../🏗️build/🚉️land/🏷️checkout/🟦️.ts */
export function orphanStateRootProofV1(root:string):OrphanStateRootProofV1{
 const shape=P.proof;let records=0,present=false;
 const judge=(folder:string,nested:boolean):boolean=>{
  const entries=readdirSync(folder,{withFileTypes:true}),names=new Set(entries.map(entry=>entry.name)),checkout=new RegExp(shape.checkoutPattern,"u");
  return entries.every(entry=>{
   if(shape.ignored.includes(entry.name))return true;
   if(!nested&&entry.name===shape.chosenDirectory)return entry.isDirectory()&&judge(join(folder,entry.name),true);
   const stem=entry.name.endsWith(shape.recordSuffix)?entry.name.slice(0,-shape.recordSuffix.length):undefined;
   if(stem!==undefined){
    const record=entry.isFile()&&checkout.test(stem)?readLandCheckoutRecordV1(join(folder,stem)):null;
    if(record===null)return false;
    const identity=landCheckoutIdentityV1(record.root);records++;
    if(!landCheckoutGoneV1(record,identity)){present=true;return true;}
    return!checkoutMayBeUnmountedV1(record.root,homedir())&&(identity!==null||absentV1(record.root))&&(identity?.dev??parentVolumeV1(record.root))===record.dev;
   }
   if(!entry.isDirectory()||!checkout.test(entry.name))return false;
   const lanes=join(folder,entry.name,shape.laneDirectory);let receipts:string[]=[];
   try{receipts=readdirSync(lanes).filter(name=>name.endsWith(shape.receiptSuffix));}catch(error){if(!missing(error))throw error;}
   for(const name of receipts){
    const live=(JSON.parse(readFileSync(join(lanes,name),"utf8")) as {liveRoot?:unknown}).liveRoot;
    if(typeof live!=="string"||live==="")return false;
    records++;
    if(existsSync(live))present=true;else if(!absentV1(live)||checkoutMayBeUnmountedV1(live,homedir())||parentVolumeV1(live)===undefined)return false;
   }
   return receipts.length>0||names.has(entry.name+shape.recordSuffix);
  });
 };
 try{return!judge(root,false)||records===0?"unproven":present?"present":"gone";}catch{return"unproven";}
}

/** 🧟️ Collects the orphan machine state roots: every directory of the state base named like an identity is judged; a stale one is removed with everything below it. At most `maximumRoots` per sweep; a dry run only names them.
 * @see ./🧪️tests/🟦️.ts */
export async function sweepOrphanStateRootsV1(ports:OrphanStateRootPortsV1,options:Readonly<{dryRun:boolean;signal?:AbortSignal}>):Promise<readonly OrphanStateRootRowV1[]>{
 const rows:OrphanStateRootRowV1[]=[];
 const commands=await ports.commands();
 let taken=0;
 for(const{base,pattern:source,depth,proof,minimumAgeMilliseconds}of ports.bases()){
 const pattern=new RegExp(source,"u");
 if(!options.dryRun)for(const leftover of ports.trash(base,P.trashPrefix,P.trashMinutes)){options.signal?.throwIfAborted();try{await ports.purge(leftover);}catch(error){options.signal?.throwIfAborted();rows.push({root:leftover,result:"failed",reason:String((error as Error)?.message??error).slice(0,120)});}}
 for(const name of ports.roots(base)){
  options.signal?.throwIfAborted();
  if(!pattern.test(name))continue;
  const root=join(base,name),prefix=root+"/";
  const consumers=ports.consumers(root),referenced=(commands??[]).some(line=>line.includes(root)),inventory={referenced,...consumers};
  const verdict=orphanStateRootVerdictV1({own:ports.own()===root||ports.own()?.startsWith(prefix)===true,table:commands!==null,referenced,...consumers,ageMs:ports.now()-ports.newestWrite(root,depth),minimumAgeMilliseconds});
  if(verdict.action==="keep"){rows.push({root,result:"kept",reason:verdict.reason,inventory});continue;}
  const proven=proof?ports.proof?.(root,base)??"unproven":"gone";
  if(proven!=="gone"){rows.push({root,result:"kept",reason:proven==="present"?"checkout-present":"unproven",inventory,bytes:ports.bytes?.(root),ageDays:Math.max(0,Math.floor((ports.now()-ports.newestWrite(root,depth))/86400000))});continue;}
  if(taken>=P.maximumRoots){rows.push({root,result:"kept",reason:"limit"});continue;}
  taken++;
  if(options.dryRun){rows.push({root,result:"would-remove",reason:"stale"});continue;}
  try{await ports.remove(root);rows.push({root,result:"removed",reason:"stale"});}catch(error){options.signal?.throwIfAborted();rows.push({root:(error as {orphanPath?:string})?.orphanPath??root,result:"failed",reason:String((error as Error)?.message??error).slice(0,120)});}
 }
 }
 return Object.freeze(rows);
}

const fill=(template:string,values:Readonly<Record<string,string|number>>):string=>template.replace(/\{(\w+)\}/gu,(_,key:string)=>String(values[key]??""));
const place=(template:string,places:Readonly<Record<string,string>>):string=>fill(template,places);
const missing=(error:unknown):boolean=>(error as NodeJS.ErrnoException)?.code==="ENOENT";
const inside=(target:string,root:string):boolean=>target===root||target.startsWith(root+"/");

/** 🧹️ Removes a quarantined tree in bounded steps, opening only owned directories on the same filesystem and never following links. */
export async function removeOrphanStateTreeV1(root:string,signal?:AbortSignal):Promise<void>{
 const path=resolve(root),check=()=>signal?.throwIfAborted(),uid=typeof process.getuid==="function"?process.getuid():undefined;let entries=0;
 await withArtifactRelativeDirectoryV1(dirname(path),check,async parent=>{const device=parent.stat().dev;
  const remove=async(owner:ArtifactRelativeDirectoryV1,name:string,full:string):Promise<void>=>{check();if(++entries>P.entryBudget)throw Error("Orphan retirement entry budget reached");let entry=await owner.entry(name);if(!entry)throw Error("Original orphan entry required");if(entry.dev!==device)throw Error("Mounted orphan child retained");
   if(entry.kind==="directory"){
    if(process.platform!=="win32"){const handle=await open(full,constants.O_RDONLY|constants.O_DIRECTORY|(constants.O_NOFOLLOW??0));try{const held=await handle.stat({bigint:true});if(!held.isDirectory()||held.dev!==entry.dev||held.ino!==entry.ino||uid!==undefined&&held.uid!==BigInt(uid))throw Error("Owned original orphan directory required");if((held.mode&0o700n)!==0o700n)await handle.chmod(Number((held.mode&0o7777n)|0o700n));}finally{await handle.close();}const current=await owner.entry(name);if(!current||current.kind!=="directory"||current.dev!==entry.dev||current.ino!==entry.ino)throw Error("Orphan directory changed");entry=current;}
    await owner.withDirectory(name,async child=>{for(const childName of await child.names())await remove(child,childName,join(full,childName));});const current=await owner.entry(name);if(!current||current.kind!=="directory"||current.dev!==entry.dev||current.ino!==entry.ino)throw Error("Orphan directory changed");entry=current;
   }
   await owner.remove(name,entry);if(entries%256===0)await new Promise<void>(resolve=>setTimeout(resolve,0));
  };
  const first=await parent.entry(basename(path));if(!first||first.kind!=="directory"||first.dev!==device)throw Error("Original unmounted orphan directory required");await remove(parent,basename(path),path);
 });
}

/** 🧟️ Counts the symbolic links directly inside the given directories whose target lies inside `root`; `null` when a directory exists but cannot be read. A missing directory holds none. */
export function linksIntoV1(root:string,directories:readonly string[],budget:number=P.consumers.entryBudget):number|null{
 let count=0;
 for(const directory of directories){
  let names:string[];
  try{names=readdirSync(directory);}catch(error){if(missing(error))continue;return null;}
  for(const name of names.slice(0,budget)){
   const path=join(directory,name);
   try{if(lstatSync(path).isSymbolicLink()&&inside(resolve(dirname(path),readlinkSync(path)),root))count++;}catch{}
  }
 }
 return count;
}

/** 🧟️ `1` when the fresh state-choice marker named like the root exists (a launch chose this root within the marker age), else `0`; `null` when the marker cannot be read. */
export function pointersToV1(root:string,home:string,now:number):number|null{
 const file=join(home,PROTECTION.marker.folder,basename(root)+PROTECTION.marker.extension);
 try{
  const bytes=Buffer.alloc(4096),fd=openSync(file,"r");
  try{return machineStateMarkerClassifyV1(bytes.subarray(0,readSync(fd,bytes,0,4096,0)).toString("utf8"),now)==="fresh"?1:0;}finally{closeSync(fd);}
 }catch(error){return missing(error)?0:null;}
}

/** 🧟️ Counts the files of the lease directories written within the minimum age whose bytes name `root`; `null` when a file or directory that exists cannot be read. */
export function leasesNamingV1(root:string,directories:readonly string[],now:number,budget:number=P.consumers.entryBudget):number|null{
 let count=0;
 for(const directory of directories){
  let names:string[];
  try{names=readdirSync(directory);}catch(error){if(missing(error))continue;return null;}
  for(const name of names.slice(0,budget)){
   const path=join(directory,name);
   try{
    const stats=statSync(path);
    if(!stats.isFile()||now-stats.mtimeMs>=P.minimumAgeMilliseconds)continue;
    const bytes=Buffer.alloc(Math.min(stats.size,P.consumers.leaseReadBytes)),fd=openSync(path,"r");
    try{readSync(fd,bytes,0,bytes.length,0);}finally{closeSync(fd);}
    if(bytes.toString("utf8").includes(root))count++;
   }catch(error){if(!missing(error))return null;}
  }
 }
 return count;
}

/** 🧟️ The line of one sweep row in the language given (`both`: English then German), `undefined` for a row not worth a line (a young root or one beyond the sweep limit). */
export function orphanStateRootLineV1(row:OrphanStateRootRowV1,language:"en"|"de"|"both"):string|undefined{
 const t=P.texts,i=row.inventory,count=(value:number|null|undefined)=>value===null||value===undefined?"?":String(value);
 const consumers=i===undefined?"-":`processes ${i.referenced?1:0}, links ${count(i.links)}, pointers ${count(i.pointers)}, leases ${count(i.leases)}`;
 const named=row.reason==="unproven"||row.reason==="checkout-present";
 const template=named?t.named:row.result==="removed"?t.removed:row.result==="would-remove"?t.wouldRemove:row.result==="failed"?t.failed:row.reason==="young"||row.reason==="limit"?undefined:t.kept;
 if(template===undefined)return undefined;
 const values={root:row.root,reason:row.reason,consumers,size:row.bytes===undefined?"?":formatDiskBytesV1(row.bytes),days:row.ageDays??"?"};
 return language==="both"?fill(template.en,values)+" / "+fill(template.de,values):fill(template[language],values);
}

const read=(program:string,args:readonly string[],signal?:AbortSignal):Promise<string|null>=>new Promise(done=>{
 let out="";
 try{
  const child=spawn(program,[...args],{stdio:["ignore","pipe","ignore"],windowsHide:true,timeout:P.commandMilliseconds,killSignal:"SIGKILL",...signal===undefined?{}:{signal}});
  child.stdout.on("data",chunk=>{out=(out+String(chunk)).slice(-16777216);});
  child.on("error",()=>done(null));
  child.on("close",code=>done(code===0?out:null));
 }catch{done(null);}
});

/** 🧟️ The machine as the sweep asks it: the state base below the home directory and the process table by `ps`. */
export function realOrphanStateRootPortsV1(options:Readonly<{signal?:AbortSignal;own?:string;home?:string;checkout?:string;capacity?:string}>={}):OrphanStateRootPortsV1{
 return Object.freeze({
  bases:()=>{const home=options.home??homedir();return P.bases.map(row=>({base:row.name==="state"?join(home,PROTECTION.stateFolder):place(row.path,{home}),pattern:row.pattern,depth:row.depth,proof:row.proof,...row.minimumAgeMilliseconds===undefined?{}:{minimumAgeMilliseconds:row.minimumAgeMilliseconds}}));},
  proof:(root,base)=>base===join(options.home??homedir(),PROTECTION.stateFolder)?machineStateRootProofV1(root):orphanStateRootProofV1(root),
  bytes:root=>treeBytesV1(root,P.entryBudget),
  roots:base=>{try{return readdirSync(base);}catch{return[];}},
  commands:async()=>{const out=await read("ps",["-axww","-o","command="],options.signal);return out===null?null:out.split("\n");},
  consumers:root=>{
  const home=options.home??homedir(),places={home,checkout:options.checkout??process.cwd(),capacity:options.capacity??join(home,"Library","Caches","semio","host-capacity")},now=Date.now();
  return{links:linksIntoV1(root,P.consumers.linkDirectories.map(row=>place(row,places))),pointers:pointersToV1(root,home,now),leases:leasesNamingV1(root,P.consumers.leaseDirectories.map(row=>place(row,places)),now)};
 },
  newestWrite:(root,depth)=>newestWriteV1(root,P.entryBudget,depth),
  remove:async root=>{const trash=join(dirname(root),P.trashPrefix+basename(root)+"-"+Date.now());renameSync(root,trash);rmSync(landCheckoutRecordPathV1(root),{force:true});try{await removeOrphanStateTreeV1(trash,options.signal);}catch(error){throw Object.assign(Error(`Orphan retirement incomplete: ${String(error)}`,{cause:error}),{orphanPath:trash});}},
  trash:(base,prefix,minutes)=>{try{return readdirSync(base).filter(name=>{if(!name.startsWith(prefix))return false;const stamp=name.slice(name.lastIndexOf("-")+1),row=lstatSync(join(base,name));return /^\d+$/u.test(stamp)&&row.isDirectory()&&!row.isSymbolicLink()&&Date.now()-Number(stamp)>=minutes*60000;}).map(name=>join(base,name));}catch{return[];}},
  purge:path=>removeOrphanStateTreeV1(path,options.signal),
  own:()=>options.own,
  now:Date.now,
 });
}
