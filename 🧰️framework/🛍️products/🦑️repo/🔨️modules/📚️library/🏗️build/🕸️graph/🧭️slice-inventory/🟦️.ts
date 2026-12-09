import {createHash} from "node:crypto";
import {canonicalJsonV1,compareCodePointsV1} from "../🕰️generations/🧮️fact-codec/🟨️.mjs";
import {diffFrontiersV1} from "../🕰️generations/🧭️frontier/🟨️.mjs";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

/** 🧭️ One project of the owner registry: only its identity and where it lives take part in the inventory. */
export type SliceOwnerV1=Readonly<{name:string;root:string;manifest:string}>;
/** 🧭️ One entry of a directory listing; a symbolic link or special file is `other` and never enters the inventory. */
export type SliceEntryV1=Readonly<{name:string;kind:"file"|"directory"|"other"}>;
/** 🧭️ The facts of one path that the inventory stamps. */
export type SliceStatV1=Readonly<{directory:boolean;file:boolean;mtimeMs:number;ino:number;mode:number}>;
/** 🧭️ A position in the change feed. */
export type SliceCursorV1=Readonly<{epoch:string;seq:number}>;
/** 🧭️ The change feed of the workspace (the change journal client satisfies it structurally): what changed under these roots (`""` is the whole workspace) after a cursor, or a refusal. Rows are `[kind, directory, path]`.
 * @see ../../../../../../📁️filesystem/🧾️observation/📜️changes/🧭️client/🟦️.ts */
export type SliceFeedV1=Readonly<{
  cursor(signal?:AbortSignal):Promise<SliceCursorV1|Readonly<{exact?:false}>>;
  since(from:SliceCursorV1,roots:readonly string[],signal?:AbortSignal):Promise<Readonly<{exact:true;cursor:SliceCursorV1;rows:readonly (readonly ["a"|"m"|"r"|"n",0|1,string])[]}>|Readonly<{exact?:false}>>;
}>;
/** 🧭️ How far an inventory is: a phase of the work, how many steps are done of how many known so far. */
export type SliceProgressV1=Readonly<{phase:"closure"|"walk"|"stamp";done:number;total:number}>;
/** 🧭️ What the inventory needs from the host: listing and stat of workspace relative paths (`""` is the root), the walk rule of the workspace and the membership predicate of the graph. `list` answers undefined for a directory that vanished. */
export type SlicePortsV1=Readonly<{
  list(directory:string):Promise<readonly SliceEntryV1[]|undefined>;
  stat(path:string):Promise<SliceStatV1|undefined>;
  descends(name:string,path:string,parent:string):boolean;
  member(file:string):boolean;
  feed?:SliceFeedV1;
  signal?:AbortSignal;
  progress?(event:SliceProgressV1):void;
  concurrency?:number;
  racyMilliseconds?:number;
  now?():number;
  manifests?:readonly string[];
}>;
/** 🧭️ The inventory of one area (a project root, or a declared path): every directory with its stamp and every member with its mode. */
export type SliceAreaV1=Readonly<{root:string;recursive:boolean;directories:readonly (readonly [string,number,number])[];members:readonly (readonly [string,number])[];capturedAt:number}>;
/** 🧭️ The inventory of the closure of a target: the areas, the sorted members of all of them and their digest; `cursor` is the feed position taken before the walk, `projectSet` the digest of the registry rows it was made for. */
export type SliceInventoryV1=Readonly<{version:1;projectSet:string;cursor?:SliceCursorV1;areas:Readonly<Record<string,SliceAreaV1>>;members:readonly (readonly [string,number])[];digest:string}>;
/** 🧭️ How one read was answered: `walked` areas were listed, `stamped` ones proved unchanged by their own stamps, `reused` ones by the feed alone; `full` names why the whole tree had to be walked instead. */
export type SliceReadV1=Readonly<{inventory:SliceInventoryV1;mode:"closure"|"full";reason?:string;walked:readonly string[];stamped:readonly string[];reused:readonly string[];listed:number;stats:number;whole?:SliceInventoryV1}>;
/** 🧭️ What one read asks for: the registry rows, the projects of the closure, the declared paths outside every project root (a file is stamped, a directory is walked below its descent rules) and the inventory to continue from. */
export type SliceRequestV1=Readonly<{owners:readonly SliceOwnerV1[];closure:readonly string[];declared?:readonly string[];previous?:SliceInventoryV1}>;

const MANIFESTS_V1=["📋️project.json","Cargo.toml"],RACY_V1=2000,CONCURRENCY_V1=32;
const flat=(root:string)=>root==="."?"":root;
const under=(root:string,path:string)=>root===""||path===root||path.startsWith(root+"/");
const baseOf=(path:string)=>path.slice(path.lastIndexOf("/")+1);
const digestOf=(members:readonly (readonly [string,number])[])=>createHash("sha256").update(canonicalJsonV1(members)).digest("hex");

/** 🧭️ The digest of the registry rows an inventory is valid for: a project that appears, vanishes or moves changes it. */
export function sliceProjectSetV1(owners:readonly SliceOwnerV1[]):string{
  return createHash("sha256").update(canonicalJsonV1([...owners].map(owner=>[owner.name,flat(owner.root),owner.manifest]).sort((a,b)=>compareCodePointsV1(String(a[0]),String(b[0]))))).digest("hex");
}

/** 🧭️ Collects the closure of `roots` by following `neighbors` (the targets of the edges the sealed graph holds for a project) one level at a time, so only the fragments of the closure are read; a project the registry does not know fails with `SLICE_UNKNOWN_PROJECT`. Cancellable between levels and reports `closure` progress. */
export async function sliceClosureV1(input:Readonly<{owners:readonly SliceOwnerV1[];roots:readonly string[];neighbors(name:string):Promise<readonly string[]>|readonly string[];signal?:AbortSignal;progress?(event:SliceProgressV1):void;concurrency?:number}>):Promise<readonly string[]>{
  const known=new Set(input.owners.map(owner=>owner.name)),seen=new Set<string>(),width=input.concurrency??CONCURRENCY_V1;
  let level=[...new Set(input.roots)];
  while(level.length>0){
    input.signal?.throwIfAborted();
    const batch=level.filter(name=>!seen.has(name));level=[];
    for(const name of batch){if(!known.has(name))throw Object.assign(refuseBuildV1("invalid","graph.unknown-project-in-the-closure",{name:String(name)}),{code:"SLICE_UNKNOWN_PROJECT"});seen.add(name);}
    for(let at=0;at<batch.length;at+=width){
      input.signal?.throwIfAborted();
      const answers=await Promise.all(batch.slice(at,at+width).map(name=>input.neighbors(name)));
      for(const names of answers)for(const name of names)if(known.has(name)&&!seen.has(name))level.push(name);
    }
    input.progress?.({phase:"closure",done:seen.size,total:seen.size+new Set(level).size});
  }
  return [...seen].sort(compareCodePointsV1);
}

/** 🧭️ Whether the walk of the whole workspace reaches `root`: every directory above it passes the descent rule. A root the walk never enters contributes nothing to a full scan, so it contributes nothing here. */
export function sliceReachableV1(ports:Pick<SlicePortsV1,"descends">,root:string):boolean{
  if(root==="")return true;
  const parts=root.split("/");
  for(let at=0;at<parts.length;at++)if(!ports.descends(parts[at]!,parts.slice(0,at+1).join("/"),parts.slice(0,at).join("/")))return false;
  return true;
}

async function pooled<T>(items:readonly T[],width:number,signal:AbortSignal|undefined,work:(item:T)=>Promise<void>):Promise<void>{
  let next=0;
  await Promise.all(Array.from({length:Math.min(width,items.length)},async()=>{while(next<items.length){signal?.throwIfAborted();await work(items[next++]!);}}));
}

type Counters={listed:number;stats:number};
type Walked={directories:Map<string,readonly [string,number,number]>;members:Map<string,readonly [string,number]>};
type Scope=Map<string,{root:string;recursive:boolean}>;
const dirOf=(path:string)=>path.includes("/")?path.slice(0,path.lastIndexOf("/")):"";
const lowerBound=(rows:readonly (readonly [string,...number[]])[],key:string)=>{let low=0,high=rows.length;while(low<high){const middle=(low+high)>>1;if(compareCodePointsV1(rows[middle]![0],key)<0)low=middle+1;else high=middle;}return low;};
const within=<T extends readonly [string,...number[]]>(rows:readonly T[],root:string):T[]=>{
  if(root==="")return [...rows];
  const prefix=root+"/",out:T[]=[];let at=lowerBound(rows,root);
  if(at<rows.length&&rows[at]![0]===root)out.push(rows[at]!);
  for(at=lowerBound(rows,prefix);at<rows.length&&rows[at]![0].startsWith(prefix);at++)out.push(rows[at]!);
  return out;
};

async function walkRootsV1(ports:SlicePortsV1,roots:readonly (readonly [string,boolean])[],counters:Counters):Promise<Walked>{
  const walked:Walked={directories:new Map(),members:new Map()},width=ports.concurrency??CONCURRENCY_V1,direct=new Set(roots.filter(([,recursive])=>!recursive).map(([root])=>root));
  const stat=async(path:string)=>{counters.stats++;return ports.stat(path);};
  let pending=roots.map(([root])=>root).filter(root=>sliceReachableV1(ports,root)),done=0,total=pending.length;
  while(pending.length>0){
    ports.signal?.throwIfAborted();
    const level=pending;pending=[];
    await pooled(level,width,ports.signal,async directory=>{
      const status=await stat(directory);
      if(status?.file){if(ports.member(directory))walked.members.set(directory,[directory,status.mode]);return;}
      if(!status?.directory)return;
      counters.listed++;
      const entries=await ports.list(directory);
      if(!entries)return;
      walked.directories.set(directory,[directory,status.mtimeMs,status.ino]);
      const files:string[]=[];
      for(const entry of entries){
        const path=directory===""?entry.name:directory+"/"+entry.name;
        if(entry.kind==="file"){if(ports.member(path))files.push(path);}
        else if(entry.kind==="directory"&&!direct.has(directory)&&ports.descends(entry.name,path,directory)){pending.push(path);total++;}
      }
      await pooled(files,width,ports.signal,async path=>{const facts=await stat(path);if(facts?.file)walked.members.set(path,[path,facts.mode]);});
      ports.progress?.({phase:"walk",done:++done,total});
    });
  }
  return walked;
}

function sortedOf(walked:Walked){
  const order=(a:readonly [string,...number[]],b:readonly [string,...number[]])=>compareCodePointsV1(a[0],b[0]);
  return {directories:[...walked.directories.values()].sort(order),members:[...walked.members.values()].sort(order)};
}

function areaOf(sorted:ReturnType<typeof sortedOf>,root:string,recursive:boolean,capturedAt:number):SliceAreaV1{
  if(recursive)return Object.freeze({root,recursive,directories:within(sorted.directories,root),members:within(sorted.members,root),capturedAt});
  return Object.freeze({root,recursive,directories:sorted.directories.filter(row=>row[0]===root),members:sorted.members.filter(row=>dirOf(row[0])===root),capturedAt});
}

function scopeOf(request:Pick<SliceRequestV1,"owners"|"declared">,closure:readonly string[]):Scope{
  const byName=new Map(request.owners.map(owner=>[owner.name,owner])),areas:Scope=new Map();
  for(const name of closure){
    const owner=byName.get(name);
    if(!owner)throw Object.assign(refuseBuildV1("invalid","graph.unknown-project-in-the-closure",{name:String(name)}),{code:"SLICE_UNKNOWN_PROJECT"});
    const root=flat(owner.root);areas.set(name,{root,recursive:root!==""});
  }
  for(const path of request.declared??[])if(![...areas.values()].some(area=>area.recursive&&under(area.root,path)))areas.set("declared:"+path,{root:path,recursive:true});
  return areas;
}

async function holdsV1(ports:SlicePortsV1,area:SliceAreaV1,counters:Counters):Promise<boolean>{
  const racy=ports.racyMilliseconds??RACY_V1;let ok=true;
  const stat=async(path:string)=>{counters.stats++;return ports.stat(path);};
  await pooled([...area.directories.map(row=>({row,directory:true})),...area.members.map(row=>({row,directory:false}))],ports.concurrency??CONCURRENCY_V1,ports.signal,async({row,directory})=>{
    if(!ok)return;
    const status=await stat(row[0]);
    if(!status)ok=false;
    else if(directory){const stamp=row as readonly [string,number,number];if(!status.directory||status.mtimeMs!==stamp[1]||status.ino!==stamp[2]||area.capturedAt-stamp[1]<racy)ok=false;}
    else if(!status.file||status.mode!==(row as readonly [string,number])[1])ok=false;
  });
  return ok;
}

function assemble(projectSet:string,cursor:SliceCursorV1|undefined,areas:Record<string,SliceAreaV1>):SliceInventoryV1{
  const all=new Map<string,readonly [string,number]>();
  for(const area of Object.values(areas))for(const row of area.members)all.set(row[0],row);
  const members=[...all.values()].sort((a,b)=>compareCodePointsV1(a[0],b[0]));
  return Object.freeze({version:1,projectSet,...cursor?{cursor}:{},areas:Object.freeze(areas),members,digest:digestOf(members)});
}

async function wholeV1(ports:SlicePortsV1,request:SliceRequestV1,counters:Counters):Promise<Readonly<{closure:SliceInventoryV1;whole:SliceInventoryV1}>>{
  const head=await ports.feed?.cursor(ports.signal),cursor=head&&"seq"in head?head:undefined,capturedAt=(ports.now??Date.now)(),sorted=sortedOf(await walkRootsV1(ports,[["",true]],counters));
  const every=scopeOf(request,request.owners.map(owner=>owner.name)),wanted=scopeOf(request,request.closure),areas:Record<string,SliceAreaV1>={},scoped:Record<string,SliceAreaV1>={};
  for(const [name,area] of every)areas[name]=areaOf(sorted,area.root,area.recursive,capturedAt);
  for(const [name,area] of wanted)scoped[name]=areas[name]??areaOf(sorted,area.root,area.recursive,capturedAt);
  const set=sliceProjectSetV1(request.owners);
  return {closure:assemble(set,cursor,scoped),whole:assemble(set,cursor,areas)};
}

/** 🧭️ The inventory a full scan of the whole workspace gives for the same closure: the reference every closure read must equal, and the answer when the project set moved. The returned `whole` inventory has an area for every project, so the next closure read can continue from it. */
export function inventoryWholeV1(ports:SlicePortsV1,request:SliceRequestV1):Promise<Readonly<{closure:SliceInventoryV1;whole:SliceInventoryV1}>>{return wholeV1(ports,request,{listed:0,stats:0});}

const moved=(area:{root:string;recursive:boolean},path:string)=>area.recursive?under(area.root,path):dirOf(path)===area.root;

/** 🧭️ Reads the inventory of the closure of a target without walking the rest of the workspace. The areas are the roots of the projects of the closure (a root project only its own files) and the declared paths. A project whose area the change feed proves quiet since `previous.cursor` is reused without listing anything; without a usable feed its own directory and member stamps decide; only a project that moved is walked, and only below its root. The whole workspace is walked only when the project set itself moved (the registry rows differ, or the feed names a manifest that appeared or vanished), because only then the closure may be wrong. The result equals the full scan restricted to the same areas, whichever way it was answered. Cancellable, with progress.
 * @see ./🧪️tests/🟦️.ts */
export async function readSliceInventoryV1(ports:SlicePortsV1,request:SliceRequestV1):Promise<SliceReadV1>{
  ports.signal?.throwIfAborted();
  const counters:Counters={listed:0,stats:0},projectSet=sliceProjectSetV1(request.owners),previous=request.previous,names=ports.manifests??MANIFESTS_V1;
  const whole=async(reason:string):Promise<SliceReadV1>=>{const found=await wholeV1(ports,request,counters);return {inventory:found.closure,mode:"full",reason,walked:Object.keys(found.closure.areas),stamped:[],reused:[],listed:counters.listed,stats:counters.stats,whole:found.whole};};
  if(previous!==undefined&&previous.projectSet!==projectSet)return whole("project-set");
  const scope=scopeOf(request,request.closure);let quiet:ReadonlySet<string>|undefined,cursor:SliceCursorV1|undefined;
  if(ports.feed){
    const head=await ports.feed.cursor(ports.signal);cursor="seq"in head?head:undefined;
    if(previous?.cursor&&cursor){
      const manifests=await ports.feed.since(previous.cursor,[""],ports.signal);
      if(manifests.exact===true&&manifests.rows.some(([kind,,path])=>(kind==="a"||kind==="r")&&names.includes(baseOf(path))))return whole("manifest");
      const answer=await ports.feed.since(previous.cursor,[...scope.values()].map(area=>area.root),ports.signal);
      if(answer.exact===true){const paths=answer.rows.map(row=>row[2]);quiet=new Set([...scope].filter(([,area])=>!paths.some(path=>moved(area,path))).map(([name])=>name));}
    }
  }
  const areas:Record<string,SliceAreaV1>={},reused:string[]=[],stamped:string[]=[],walk:[string,{root:string;recursive:boolean}][]=[];
  let done=0;
  for(const [name,area] of scope){
    ports.signal?.throwIfAborted();
    const kept=previous?.areas[name];
    if(kept&&kept.root===area.root&&kept.recursive===area.recursive){
      if(quiet?.has(name)&&(kept.directories.length===0&&kept.members.length===0||(counters.stats++,(await ports.stat(area.root))!==undefined))){areas[name]=kept;reused.push(name);continue;}
      if(quiet===undefined&&await holdsV1(ports,kept,counters)){areas[name]=kept;stamped.push(name);ports.progress?.({phase:"stamp",done:++done,total:scope.size});continue;}
    }
    walk.push([name,area]);
  }
  if(walk.length>0){
    const capturedAt=(ports.now??Date.now)(),recursive=[...new Set(walk.filter(([,area])=>area.recursive).map(([,area])=>area.root))].sort(compareCodePointsV1);
    const outer=recursive.filter((root,at)=>!recursive.some((other,index)=>index<at&&under(other,root))).map(root=>[root,true] as const),shallow=walk.some(([,area])=>!area.recursive);
    const sorted=sortedOf(await walkRootsV1(ports,[...shallow?[["",false] as const]:[],...outer],counters));
    for(const [name,area] of walk)areas[name]=areaOf(sorted,area.root,area.recursive,capturedAt);
  }
  const ordered:Record<string,SliceAreaV1>={};for(const name of scope.keys())ordered[name]=areas[name]!;
  return {inventory:assemble(projectSet,cursor,ordered),mode:"closure",walked:walk.map(([name])=>name),stamped,reused,listed:counters.listed,stats:counters.stats};
}

/** 🧭️ A membership frontier of the sealed generation: every directory with its stamp and every member with its mode, the root directory named `.`. */
export type SliceFrontierV1=Readonly<{capturedAt:number;directories:readonly (readonly [string,number,number])[];members:readonly (readonly [string,number])[]}>;
/** 🧭️ What changed below `roots` since a frontier was captured, and how it was answered. `changes` have the shape of the frontier diff (`added`, `removed`, `changed`, per path and directory flag). */
export type SliceFrontierChangesV1=Readonly<{changes:readonly Readonly<{path:string;kind:"added"|"removed"|"changed";directory:boolean}>[];walked:readonly string[];stamped:readonly string[];listed:number;stats:number}>;

/** 🧭️ Answers the membership question of a closure read from the sealed frontier: the areas of `roots` are cut out of the frontier (the sealed per-project stamps), proven unchanged by their own stamps or walked again below their root only, and the differences are the changes of the closure. The rest of the tree is neither listed nor stamped, so the cost follows the closure, not the workspace. A root `.` is the root project: its own files only. The caller must treat the answer as partial: the digest and frontier of the whole tree stay the sealed ones.
 * @see ./🧪️tests/🟦️.ts */
export async function sliceChangesOfFrontierV1(ports:SlicePortsV1,frontier:SliceFrontierV1,roots:readonly string[]):Promise<SliceFrontierChangesV1>{
  const unique=[...new Set(roots.map(flat))].sort(compareCodePointsV1),owners:SliceOwnerV1[]=unique.map(root=>({name:root===""?".":root,root:root===""?".":root,manifest:""}));
  const named=(path:string)=>path==="."?"":path,sorted={directories:frontier.directories.map(row=>[named(row[0]),row[1],row[2]] as const).sort((a,b)=>compareCodePointsV1(a[0],b[0])),members:[...frontier.members].sort((a,b)=>compareCodePointsV1(a[0],b[0]))};
  const areas:Record<string,SliceAreaV1>={};
  for(const owner of owners){const root=flat(owner.root);areas[owner.name]=areaOf(sorted,root,root!=="",frontier.capturedAt);}
  const previous:SliceInventoryV1=Object.freeze({version:1,projectSet:sliceProjectSetV1(owners),areas,members:[],digest:""});
  const read=await readSliceInventoryV1({...ports,racyMilliseconds:ports.racyMilliseconds??RACY_V1},{owners,closure:owners.map(owner=>owner.name),previous});
  const rows=(pick:(area:SliceAreaV1)=>readonly (readonly [string,...number[]])[],from:Readonly<Record<string,SliceAreaV1>>)=>{const all=new Map<string,readonly [string,...number[]]>();for(const name of read.walked)for(const row of pick(from[name]!))all.set(row[0],row);return [...all.values()];};
  const dot=(path:string)=>path===""?".":path;
  const side=(from:Readonly<Record<string,SliceAreaV1>>)=>({directories:rows(area=>area.directories,from).map(row=>[dot(row[0]),row[1],row[2]] as [string,number,number]),members:rows(area=>area.members,from) as [string,number][]});
  const changes=read.walked.length===0?[]:diffFrontiersV1(side(areas),side(read.inventory.areas) as never) as SliceFrontierChangesV1["changes"];
  return{changes,walked:read.walked,stamped:read.stamped,listed:read.listed,stats:read.stats};
}
