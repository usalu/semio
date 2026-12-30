import{existsSync,lstatSync,readFileSync,readdirSync,realpathSync}from"node:fs";
import{basename,dirname,join,relative,sep}from"node:path";
import{fleetCollectBothV1,type FleetCollectClassOutcomeV1,type FleetCollectItemV1,type FleetCollectKeptV1}from"../🟦️.ts";
import{formatDiskBytesV1}from"../../../../../../../🔨️modules/🏃️process/🏗️build/💽️disk/🟦️.ts";
import{workAtV1}from"../../../⚡️caching/💾️storage/🧾️ledger/🛟️work/🟦️.ts";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};

const L=schema.definitions.Policy.const.leakedImages;

/** 💿️ The declared rule of the leaked-image class: extensions, ages, the creator record, the roots and what is never touched. */
export const LEAKED_IMAGE_POLICY_V1=L;
/** 💿️ Why an image stays or goes; `remove` reasons are `creator-gone` and `foreign-aged`, and `attached-creator-gone` and `attached-foreign-aged` for an image that is still attached (it is detached first). */
export type LeakedImageReasonV1="outside-roots"|"declared-cache-image"|"attach-unknown"|"handles-unknown"|"open-handle"|"creator-alive"|"young"|"creator-gone"|"foreign-aged"|"attached-creator-gone"|"attached-foreign-aged"|"detach-failed"|"remove-failed";
/** 💿️ What is known about one image file: inside a declared root, declared as a cache image, attached (`null` = the attach table cannot be read), holders (`null` = unknown), the state of its recorded creator and the age since its last modification. */
export type LeakedImageFactsV1=Readonly<{inside:boolean;declared:boolean;mounted:boolean|null;handles:number|null;creator:"alive"|"gone"|"none";ageMs:number}>;
export type LeakedImageVerdictV1=Readonly<{action:"remove"|"keep";reason:LeakedImageReasonV1}>;

/** 💿️ The decision table, first matching row wins: outside the roots, a declared cache image, attach table unreadable, open handles unreadable (`handles` never counts the disk-image helper that an attached image has open), an open handle, a live creator, younger than its limit (the short limit when the creator is recorded and gone, the declared age for a foreign file), then removable as `creator-gone` or `foreign-aged`, with the prefix `attached-` when the image is still attached. An attached image that nothing else holds and that stayed unchanged for the limit is a leak like any other: the disk-image helper holds it only because nobody detached it. Pure.
 * @see ./🧪️tests/🟦️.ts */
export function decideLeakedImageV1(facts:LeakedImageFactsV1,policy:typeof L=L):LeakedImageVerdictV1{
 const keep=(reason:LeakedImageReasonV1):LeakedImageVerdictV1=>({action:"keep",reason});
 if(!facts.inside)return keep("outside-roots");
 if(facts.declared)return keep("declared-cache-image");
 if(facts.mounted===null)return keep("attach-unknown");
 if(facts.handles===null)return keep("handles-unknown");
 if(facts.handles>0)return keep("open-handle");
 if(facts.creator==="alive")return keep("creator-alive");
 const gone=facts.creator==="gone";
 if(facts.ageMs<(gone?policy.creatorGoneAgeMilliseconds:policy.foreignAgeMilliseconds))return keep("young");
 return{action:"remove",reason:`${facts.mounted?"attached-":""}${gone?"creator-gone":"foreign-aged"}`as LeakedImageReasonV1};
}

/** 💿️ What the scan asks of the machine; tests replace each. `attached` answers the devices of every attached or mounted image by its real path (`null` when the table cannot be read, as on Windows), `detach` detaches the devices of one (`false` when it stays attached), `holders` the processes other than the disk-image helper holding one open (`null` when unknown). */
export type LeakedImagePortsV1=Readonly<{now():number;attached(signal?:AbortSignal):Promise<ReadonlyMap<string,readonly string[]>|null>;detach(image:string,devices:readonly string[],signal?:AbortSignal):Promise<boolean>;holders(path:string,directory:boolean,signal?:AbortSignal):Promise<number|null>;alive(pid:number):boolean;scratchRoots():readonly string[]}>;
export type LeakedImageRowV1=Readonly<{path:string;full:string;directory:boolean;bytes:number;ageMs:number;devices:readonly string[]}&LeakedImageVerdictV1>;
/** 💿️ Whether a removable verdict is for an image that is still attached and must be detached first. */
export const leakedImageDetachesV1=(reason:LeakedImageReasonV1):boolean=>reason.startsWith("attached-");

const withinV1=(path:string,folder:string):boolean=>path===folder||path.startsWith(folder.endsWith(sep)?folder:folder+sep);
const named=(name:string):boolean=>L.extensions.some(extension=>name.toLowerCase().endsWith(extension));

const turn=():Promise<void>=>new Promise(done=>setImmediate(done));
const YIELD_EVERY=256;

async function measure(path:string,directory:boolean,budget:{left:number}):Promise<Readonly<{bytes:number;newestMs:number}>>{
 let bytes=0,newest=0,visited=0;const stack=[path];
 while(stack.length>0){
  if(++visited%YIELD_EVERY===0)await turn();
  const current=stack.pop()!;let stats;try{stats=lstatSync(current);}catch{continue;}
  newest=Math.max(newest,stats.mtimeMs);
  if(stats.isDirectory()){if(directory)try{for(const name of readdirSync(current))if(budget.left-->0)stack.push(join(current,name));}catch{}}
  else bytes+=process.platform==="win32"||!(stats.blocks>0)?stats.size:stats.blocks*512;
 }
 return{bytes,newestMs:newest};
}

function creatorOf(path:string,alive:(pid:number)=>boolean):"alive"|"gone"|"none"{
 try{const pid=(JSON.parse(readFileSync(path+L.creatorSuffix,"utf8")) as{pid?:unknown}).pid;return typeof pid==="number"&&Number.isSafeInteger(pid)&&pid>0?alive(pid)?"alive":"gone":"none";}catch{return"none";}
}

/** 💿️ Finds every disk image file (`.sparseimage`, `.sparsebundle`, `.dmg`, `.vhd`, `.vhdx`, `.img`) below the ticket folders of `root`, the declared scratch roots and every folder of `.cache` that is not a partition store (`.cache/b`: where the census of the worker lists `cache/<name>`, so the scratch folders of crashed processes are found where the disk census says they are), never below a `node_modules` or `.git` folder or a folder of somebody's lost, recovered, conflicting or held work, never following links, each root within its own entry budget, and judges each with the decision table; the attach table and the holders are asked only for what no earlier row already keeps. `complete` is false when a budget or the signal ended a walk. A read only; nothing is removed here.
 * @see ./🧪️tests/🟦️.ts */
export async function scanLeakedImagesV1(root:string,ports:LeakedImagePortsV1,options:Readonly<{signal?:AbortSignal;entryBudget?:number}>={}):Promise<Readonly<{rows:readonly LeakedImageRowV1[];roots:readonly string[];complete:boolean;attachKnown:boolean}>>{
 const cache=join(root,L.cacheDirectory),declaredRoots=L.declaredDirectories.map(name=>join(cache,name)),limit=options.entryBudget??L.entryBudget;
 let folders:string[]=[];try{folders=readdirSync(cache,{withFileTypes:true}).filter(entry=>entry.isDirectory()&&!entry.isSymbolicLink()&&!L.declaredDirectories.includes(entry.name)).map(entry=>join(cache,entry.name)).sort();}catch{}
 const roots=[...new Set([join(root,...L.ticketsDirectory),...ports.scratchRoots(),...folders])],budget={left:limit},rows:LeakedImageRowV1[]=[],seen=new Set<string>();
 let attached:ReadonlyMap<string,readonly string[]>|null|undefined,complete=true;
 const table=async():Promise<ReadonlyMap<string,readonly string[]>|null>=>attached===undefined?(attached=await ports.attached(options.signal)):attached;
 const judge=async(path:string,directory:boolean):Promise<void>=>{
  if(seen.has(path))return;
  seen.add(path);
  const size=await measure(path,directory,budget),ageMs=Math.max(0,ports.now()-size.newestMs),shown=withinV1(path,root)?relative(root,path):path;
  const declared=declaredRoots.some(folder=>withinV1(path,folder))||L.declaredNames.includes(basename(path))||existsSync(join(dirname(path),L.declaredMarker));
  const neutral:LeakedImageFactsV1={inside:true,declared,mounted:false,handles:0,creator:"none",ageMs:Number.MAX_SAFE_INTEGER};
  let verdict=decideLeakedImageV1(neutral),mounted:boolean|null=false,handles:number|null=0,devices:readonly string[]=[];
  if(verdict.action==="remove"){const known=await table();let real=path;try{real=realpathSync(path);}catch{}const found=known?.get(path)??known?.get(real);devices=found??[];mounted=known===null?null:found!==undefined;verdict=decideLeakedImageV1({...neutral,mounted});}
  if(verdict.action==="remove"){handles=await ports.holders(path,directory,options.signal);verdict=decideLeakedImageV1({...neutral,mounted,handles});}
  if(verdict.action==="remove")verdict=decideLeakedImageV1({inside:true,declared,mounted,handles,creator:creatorOf(path,ports.alive),ageMs});
  rows.push(Object.freeze({path:shown,full:path,directory,bytes:size.bytes,ageMs,devices,...verdict}));
 };
 for(const start of roots){
  budget.left=limit;
  const stack:Array<Readonly<{path:string;depth:number}>>=[{path:start,depth:0}];
  while(stack.length>0){
   if(options.signal?.aborted===true||budget.left<=0){complete=false;break;}
   await turn();
   const{path,depth}=stack.pop()!;let entries;try{entries=readdirSync(path,{withFileTypes:true});}catch{continue;}
   entries.sort((first,second)=>first.name<second.name?-1:1);
   for(const entry of entries){
    if(entry.isSymbolicLink()||budget.left--<=0)continue;
    const full=join(path,entry.name);
    if(entry.isDirectory()){
     if(named(entry.name))await judge(full,true);
     else if(depth<L.maximumDepth&&workAtV1(full)!=="inside"&&!L.skipNames.includes(entry.name)&&full!==cache)stack.push({path:full,depth:depth+1});
    }else if(entry.isFile()&&named(entry.name))await judge(full,false);
   }
  }
 }
 return Object.freeze({rows:Object.freeze(rows.sort((first,second)=>first.path<second.path?-1:1)),roots:Object.freeze(roots.map(path=>withinV1(path,root)?relative(root,path):path)),complete,attachKnown:attached!==null});
}

/** 💿️ The collector of the class `leaked-images`: scans, then removes every image the table releases (or, in a dry run, only counts it): an image that is still attached is detached first and stays as `detach-failed` when that fails, each removal takes the record of its creator with it, an image that cannot be removed stays as `remove-failed`. Answers the bytes, what was kept grouped by reason and one by one with its size and reason (largest first), and the removed images (largest first, bounded). Nothing outside the declared roots, no declared cache image, nothing held open, younger than its limit or owned by a live creator is ever touched.
 * @see ./🧪️tests/🟦️.ts */
export async function collectLeakedImagesV1(root:string,ports:LeakedImagePortsV1,options:Readonly<{dryRun:boolean;signal?:AbortSignal;report?(line:string):void;remove(path:string,directory:boolean):Promise<void>;entryBudget?:number}>):Promise<FleetCollectClassOutcomeV1>{
 const scan=await scanLeakedImagesV1(root,ports,{...options.signal===undefined?{}:{signal:options.signal},...options.entryBudget===undefined?{}:{entryBudget:options.entryBudget}}),kept=new Map<string,{count:number;bytes:number}>(),items:FleetCollectItemV1[]=[],keptItems:FleetCollectItemV1[]=[];
 let bytes=0;
 const keep=(reason:string,row:Readonly<{path:string;bytes:number}>):void=>{const group=kept.get(reason)??{count:0,bytes:0};kept.set(reason,{count:group.count+1,bytes:group.bytes+row.bytes});keptItems.push({path:row.path,bytes:row.bytes,reason});};
 options.report?.(fleetCollectBothV1("item.scan-roots",{count:scan.roots.length,roots:scan.roots.join(", ")}));
 for(const row of scan.rows){
  options.signal?.throwIfAborted();
  if(row.action==="keep"){keep(row.reason,row);continue;}
  const values={path:row.path,bytes:formatDiskBytesV1(row.bytes),reason:fleetCollectBothV1(`reason.${row.reason}`)};
  if(options.dryRun){bytes+=row.bytes;items.push({path:row.path,bytes:row.bytes,reason:row.reason});options.report?.(fleetCollectBothV1("item.would-remove",values));continue;}
  try{
   if(leakedImageDetachesV1(row.reason)){
    if(!await ports.detach(row.path,row.devices,options.signal)){keep("detach-failed",row);options.report?.(fleetCollectBothV1("item.failed",{path:row.path,message:fleetCollectBothV1("reason.detach-failed")}));continue;}
    options.report?.(fleetCollectBothV1("item.detach",{path:row.path,devices:row.devices.join(", ")}));
   }
   await options.remove(row.full,row.directory);
   await options.remove(row.full+L.creatorSuffix,false).catch(()=>{});
   bytes+=row.bytes;items.push({path:row.path,bytes:row.bytes,reason:row.reason});options.report?.(fleetCollectBothV1("item.remove",values));
  }catch(error){keep("remove-failed",row);options.report?.(fleetCollectBothV1("item.failed",{path:row.path,message:String((error as Error)?.message??error).slice(0,200)}));}
 }
 if(!scan.complete)options.report?.(fleetCollectBothV1("item.scan-partial",{root:scan.roots.join(", "),entries:options.entryBudget??L.entryBudget}));
 const grouped:FleetCollectKeptV1[]=[...kept].map(([reason,row])=>({reason,...row})).sort((first,second)=>second.bytes-first.bytes||(first.reason<second.reason?-1:1));
 return{bytes,kept:grouped,keptItems:keptItems.sort((first,second)=>second.bytes-first.bytes||(first.path<second.path?-1:1)),items:items.sort((first,second)=>second.bytes-first.bytes||(first.path<second.path?-1:1))};
}
