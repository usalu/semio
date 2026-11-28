import{lstatSync}from"node:fs";
import{execFile}from"node:child_process";
import{opendir,readdir,rm}from"node:fs/promises";
import{join,relative}from"node:path";
import{localOutputHoldersV1}from"./m137.ts";
import{readLeaseReportV1}from"../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📋️status/🟦️.ts";
import schema from"./m19.json"with{type:"json"};

const P=schema.definitions.Policy.const,texts=schema.definitions.Texts.const,GIB=2**30;
/** 🗂️ The authored classes of directories the cache ledger cannot see, and the age after which an unowned one may go.
 * @see ./🧬️schema/🔣️.json */
export const HOST_BUDGET_OWNERS_POLICY_V1=P;
export type HostBudgetOwnerClassV1=(typeof P.classes)[number];
export type HostBudgetOwnerReasonV1="owned"|"link"|"unmeasured"|"quiet"|"young"|"holders-unknown"|"held"|"lease-unknown"|"leased"|"attached-unknown"|"attached"|"reclaim";
export type HostBudgetOwnerDecisionInputV1=Readonly<{owned:boolean;link:boolean;complete:boolean;idleMs:number;quietMs:number;reclaimAfterMs:number;holders:readonly number[]|null;leased:boolean|null;attached:boolean|null}>;
export type HostBudgetOwnerDecisionV1=Readonly<{action:"keep"|"reclaim";reason:HostBudgetOwnerReasonV1}>;

const NFC=(value:string):string=>value.normalize("NFC");
/** 🧭️ The class of a directory by its path below the checkout (segments, `*` stands for any one): the first class whose pattern matches, `undefined` for a path no class declares (the cache ledger or nobody). */
export function hostBudgetOwnerClassOfV1(segments:readonly string[]):HostBudgetOwnerClassV1|undefined{
 return P.classes.find(row=>{const pattern:readonly string[]=row.pattern;return pattern.length===segments.length&&pattern.every((part,index)=>part==="*"||NFC(part)===NFC(segments[index]!));});
}

/** ⚖️ The whole decision table of an unowned directory, pure: an owned directory is its owner's business and never touched here; then a link, a directory too big to judge, one written within the quiet time or younger than the reclaim age, any unknown or positive answer of the three identity checks (live processes holding a file or naming it, leases naming it, attached images backed by it) keep it; only an unowned, idle, unheld, unleased, unattached directory is reclaimed. Language-agnostic: the Python model beside the tests decides the same rows alike.
 * @see ./🧬️schema/🔣️.json */
export function decideUnownedReclaimV1(input:HostBudgetOwnerDecisionInputV1):HostBudgetOwnerDecisionV1{
 const keep=(reason:HostBudgetOwnerReasonV1):HostBudgetOwnerDecisionV1=>({action:"keep",reason});
 if(input.owned)return keep("owned");
 if(input.link)return keep("link");
 if(!input.complete)return keep("unmeasured");
 if(input.idleMs<input.quietMs)return keep("quiet");
 if(input.idleMs<input.reclaimAfterMs)return keep("young");
 if(input.holders===null)return keep("holders-unknown");
 if(input.holders.length>0)return keep("held");
 if(input.leased===null)return keep("lease-unknown");
 if(input.leased)return keep("leased");
 if(input.attached===null)return keep("attached-unknown");
 if(input.attached)return keep("attached");
 return{action:"reclaim",reason:"reclaim"};
}

export type HostBudgetOwnerRowV1=Readonly<{path:string;class:string;bytes:number;files:number;idleDays:number;decision:HostBudgetOwnerDecisionV1;pids?:readonly number[]}>;
export type HostBudgetOwnerMeasureV1=Readonly<{complete:boolean;newestMs:number;files:number;bytes:number}>;
export type HostBudgetOwnerPortsV1=Readonly<{
 now():number;
 members?(root:string):Promise<readonly string[]>;
 entries?(directory:string):Promise<readonly string[]>;
 link?(path:string):boolean;
 measure?(path:string,budget:number,signal?:AbortSignal):Promise<HostBudgetOwnerMeasureV1>;
 holders?(path:string,signal?:AbortSignal):Promise<readonly number[]|null>;
 leased?(path:string):Promise<boolean|null>;
 attached?(path:string):Promise<boolean|null>;
 remove?(path:string):Promise<void>;
 signal?:AbortSignal;
 progress?(done:number,total:number,path:string):void;
}>;

const names=async(directory:string):Promise<string[]>=>{try{return(await readdir(directory,{withFileTypes:true})).filter(entry=>entry.isDirectory()&&!entry.isSymbolicLink()).map(entry=>entry.name).sort();}catch{return[];}};
const measureDefault=async(path:string,budget:number,signal?:AbortSignal):Promise<HostBudgetOwnerMeasureV1>=>{
 let files=0,bytes=0,newest=0,seen=0;const stack=[path];
 try{newest=lstatSync(path).mtimeMs;}catch{return{complete:false,newestMs:0,files:0,bytes:0};}
 while(stack.length>0){
  const current=stack.pop()!;let directory;try{directory=await opendir(current);}catch{continue;}
  for await(const entry of directory){
   if(budget--<=0||signal?.aborted===true)return{complete:false,newestMs:newest,files,bytes};
   if(++seen%P.yieldEvery===0)await new Promise<void>(done=>setImmediate(done));
   const full=join(current,entry.name);let stats;try{stats=lstatSync(full);}catch{continue;}
   newest=Math.max(newest,stats.mtimeMs);
   if(stats.isDirectory())stack.push(full);else{files++;bytes+=stats.size;}
  }
 }
 return{complete:true,newestMs:newest,files,bytes};
};
const attachedDefault=(path:string):Promise<boolean|null>=>new Promise(done=>{
 if(process.platform==="win32")return done(null);
 const listing=process.platform==="darwin"?["/usr/bin/hdiutil",["info"]]as const:["/bin/cat",["/proc/mounts"]]as const,needles=[path,NFC(path),path.normalize("NFD")];
 execFile(listing[0],listing[1],{timeout:20000,maxBuffer:32*2**20},(error,stdout)=>{
  if(error!==null)return done(null);
  const text=String(stdout);done(needles.some(needle=>text.includes(needle)));
 });
});

/** 🗺️ Every directory the classes declare below `root`: the members of the checkout first (a class whose pattern starts with `*`), then the fixed segments; `*` segments expand through the directory listing. Bounded by the declared patterns, never a walk of the tree. */
export async function hostBudgetOwnerCandidatesV1(root:string,ports:Pick<HostBudgetOwnerPortsV1,"members"|"entries">={}):Promise<readonly Readonly<{path:string;class:HostBudgetOwnerClassV1}>[]>{
 const list=ports.entries??names,members=ports.members??(async(base:string)=>(await list(base)).filter(name=>!P.ignoredMembers.includes(name))),found:{path:string;class:HostBudgetOwnerClassV1}[]=[];
 for(const row of P.classes){
  let current=[root];
  const pattern:readonly string[]=row.pattern;
  for(const segment of pattern){
   const next:string[]=[];
   for(const base of current){
    if(segment==="*")next.push(...(pattern[0]==="*"&&base===root?await members(base):await list(base)).map(name=>join(base,name)));
    else next.push(join(base,segment));
   }
   current=segment==="*"?next:next.filter(path=>{try{return lstatSync(path).isDirectory();}catch{return false;}});
  }
  for(const path of current)found.push({path,class:row});
 }
 return found.sort((left,right)=>left.path<right.path?-1:left.path>right.path?1:0);
}

/** 🔭️ Judges every candidate directory of the classes: owned ones are listed as kept, an unowned one is measured (bounded, cancellable), asked the three identity questions only when its age already admits reclaiming it (so an idle machine never runs `lsof` over young folders) and decided by `decideUnownedReclaimV1`. A pure read: nothing is removed here. */
export async function scanHostBudgetOwnersV1(root:string,ports:HostBudgetOwnerPortsV1,options:Readonly<{reclaimAfterMs?:number;quietMs?:number;entryBudget?:number;leaseDirectory?:string;environment?:Readonly<Record<string,string|undefined>>}>={}):Promise<readonly HostBudgetOwnerRowV1[]>{
 const reclaimAfterMs=options.reclaimAfterMs??P.unownedReclaimAfterMilliseconds,quietMs=options.quietMs??P.unownedQuietMilliseconds,candidates=await hostBudgetOwnerCandidatesV1(root,ports),rows:HostBudgetOwnerRowV1[]=[];
 let budget=options.entryBudget??P.entryBudget;
 const measure=ports.measure??measureDefault,link=ports.link??((path:string)=>{try{return lstatSync(path).isSymbolicLink();}catch{return false;}});
 const holders=ports.holders??((path:string,signal?:AbortSignal)=>localOutputHoldersV1(path,path,{signal})),attached=ports.attached??attachedDefault;
 const leased=ports.leased??(async(path:string)=>{
  if(options.leaseDirectory===undefined)return null;
  try{const report=readLeaseReportV1(options.leaseDirectory,options.environment??process.env,ports.now(),0),needles=[path,NFC(path),path.normalize("NFD")];return[...report.holders,...report.waiters].some(row=>needles.some(needle=>row.resource.includes(needle)));}catch{return null;}
 });
 for(const[index,candidate]of candidates.entries()){
  ports.signal?.throwIfAborted();ports.progress?.(index,candidates.length,candidate.path);
  const owned=candidate.class.owner!==null,path=relative(root,candidate.path);
  if(owned){rows.push({path,class:candidate.class.id,bytes:0,files:0,idleDays:0,decision:decideUnownedReclaimV1({owned,link:false,complete:true,idleMs:0,quietMs,reclaimAfterMs,holders:[],leased:false,attached:false})});continue;}
  const isLink=link(candidate.path),measured=isLink?{complete:true,newestMs:ports.now(),files:0,bytes:0}:await measure(candidate.path,budget,ports.signal);
  budget=Math.max(0,budget-measured.files);
  const idleMs=Math.max(0,ports.now()-measured.newestMs),admits=!isLink&&measured.complete&&idleMs>=Math.max(quietMs,reclaimAfterMs);
  const found=admits?await holders(candidate.path,ports.signal):[],pids=found===null||found.length===0?undefined:found,isLeased=admits&&(found?.length??0)===0?await leased(candidate.path):false,isAttached=admits&&(found?.length??0)===0&&isLeased===false?await attached(candidate.path):false;
  const decision=decideUnownedReclaimV1({owned,link:isLink,complete:measured.complete,idleMs,quietMs,reclaimAfterMs,holders:found,leased:isLeased,attached:isAttached});
  rows.push({path,class:candidate.class.id,bytes:measured.bytes,files:measured.files,idleDays:Math.floor(idleMs/86400000),decision,...pids===undefined?{}:{pids}});
 }
 return Object.freeze(rows);
}

/** 🧹️ Reclaims the unowned directories a scan decided to reclaim, one at a time, each judged again right before its removal (a process that arrived meanwhile keeps it), progress after every step, cancellation between steps; a failing removal never stops the next. `dryRun` removes nothing. Returns the paths removed (or that would be) and the failures. */
export async function collectHostBudgetOwnersV1(root:string,ports:HostBudgetOwnerPortsV1,options:Readonly<{dryRun?:boolean;reclaimAfterMs?:number;quietMs?:number;entryBudget?:number;leaseDirectory?:string}>={}):Promise<Readonly<{rows:readonly HostBudgetOwnerRowV1[];removed:readonly string[];failed:readonly Readonly<{path:string;message:string}>[]}>>{
 const rows=await scanHostBudgetOwnersV1(root,ports,options),removed:string[]=[],failed:{path:string;message:string}[]=[],erase=ports.remove??((path:string)=>rm(path,{recursive:true,force:true,maxRetries:2})),todo=rows.filter(row=>row.decision.action==="reclaim");
 for(const[index,row]of todo.entries()){
  ports.signal?.throwIfAborted();
  const absolute=join(root,row.path),again=await hostBudgetOwnerRecheckV1(absolute,ports,options);
  if(again.action!=="reclaim")continue;
  if(options.dryRun!==true){try{await erase(absolute);}catch(error){failed.push({path:row.path,message:String((error as Error)?.message??error).slice(0,200)});continue;}}
  removed.push(row.path);ports.progress?.(index+1,todo.length,row.path);
 }
 return Object.freeze({rows,removed,failed});
}
async function hostBudgetOwnerRecheckV1(path:string,ports:HostBudgetOwnerPortsV1,options:Readonly<{reclaimAfterMs?:number;quietMs?:number;leaseDirectory?:string}>):Promise<HostBudgetOwnerDecisionV1>{
 const reclaimAfterMs=options.reclaimAfterMs??P.unownedReclaimAfterMilliseconds,quietMs=options.quietMs??P.unownedQuietMilliseconds,measured=await(ports.measure??measureDefault)(path,P.entryBudget,ports.signal),idleMs=Math.max(0,ports.now()-measured.newestMs);
 const found=await(ports.holders??((target:string,signal?:AbortSignal)=>localOutputHoldersV1(target,target,{signal})))(path,ports.signal);
 return decideUnownedReclaimV1({owned:false,link:(ports.link??(()=>false))(path),complete:measured.complete,idleMs,quietMs,reclaimAfterMs,holders:found,leased:ports.leased===undefined?false:await ports.leased(path),attached:ports.attached===undefined?false:await ports.attached(path)});
}

const size=(bytes:number):string=>bytes>=GIB?(bytes/GIB).toFixed(1)+" GiB":(bytes/2**20).toFixed(0)+" MiB";
const fill=(text:string,values:Readonly<Record<string,string|number>>):string=>text.replace(/\{(\w+)\}/gu,(_,name:string)=>String(values[name]??""));
/** 💬️ The bilingual lines `repo doctor` prints for the unowned directories: path, size, idle days and whether they are reclaimed (largest first, at most `maximumListed`); owned rows are not listed. */
export function hostBudgetOwnerLinesV1(rows:readonly HostBudgetOwnerRowV1[]):readonly string[]{
 const unowned=rows.filter(row=>row.decision.reason!=="owned").sort((left,right)=>right.bytes-left.bytes||(left.path<right.path?-1:1)).slice(0,P.maximumListed);
 return unowned.flatMap(row=>(["en","de"] as const).map(language=>fill(texts.listed[language],{path:row.path,size:size(row.bytes),days:row.idleDays,verdict:texts[row.decision.action==="reclaim"?"verdict.reclaim":("reason."+row.decision.reason)as keyof typeof texts][language]})));
}
