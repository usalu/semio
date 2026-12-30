/** 📡️ The guard over a real tree and store: journal puts in, mesh reads of the missing half, a landable stage and the explicit placement out.
 * @see ../../🟦️.ts */
import{createHash}from"node:crypto";
import{existsSync,mkdirSync,readFileSync,readdirSync,renameSync,statSync,writeFileSync}from"node:fs";
import{dirname,join}from"node:path";
import policy from "../../🔣️.json";
import{compileIgnoreV1,sharedV1}from"../../../🚧️boundary/🟦️.ts";
import{excludedPathV1,newFoldersV1,holderOfV1,messageV1,missingHalvesV1,placementRefusalV1,unpublishedV1,tugOfWarV1,type EntryV1,type TugV1,type CandidateV1,type MissingV1,type SourceFactsV1,type TreeViewV1}from"../../🟦️.ts";

export type PutV1={origin:string;hlc:string;path:string;sha256:string;deleted?:true;set?:{id:string;size:number}};
export type HolderV1={origin:string;sha256:string;writtenMs:number};
export type FindingV1={key:string;missing:MissingV1;sinceMs:number;put:PutV1|null;holder:HolderV1|null;stage:string|null;message:{en:string;de:string}};
export type GuardStateV1={cursor:Record<string,number>;pending:Record<string,{missing:MissingV1;sinceMs:number;put:PutV1|null}>;findings:Record<string,FindingV1>;unasked:string[];senders:Record<string,string[]>;blockedAtMs:number};
export type AnswerV1={text:string;writtenMs:number};
/** 🌍️ Everything outside the guard: the live tree, the store, the peers, the promotion, Cargo and the blocker list. */
export type GuardWorldV1={
 root:string;store:string;state:string;now():number;facts:SourceFactsV1;
 ask(origin:string,path:string):Promise<AnswerV1|undefined>;
 blocked():{atMs:number;paths:string[];reason:string};
 loads(manifest:string):Promise<string|null>;
 report(origin:string,findings:FindingV1[]):Promise<void>;
};

export const shaV1=(text:string|Uint8Array):string=>createHash("sha256").update(text).digest("hex");
const readable=(file:string):string|undefined=>{try{return readFileSync(file,"utf8");}catch{return undefined;}};
export const liveViewV1=(root:string):TreeViewV1=>({text:path=>readable(join(root,path))});
const write=(file:string,text:string)=>{mkdirSync(dirname(file),{recursive:true});writeFileSync(`${file}.tmp`,text);renameSync(`${file}.tmp`,file);};
const entries=(directory:string):string[]=>{try{return readdirSync(directory);}catch{return[];}};
const SOURCE=/(?:\.(?:ts|tsx|mts|rs)|(?:^|\/)Cargo\.toml)$/u;

/** 🚦️ Runs a task over all items with at most `width` at once: every mesh call costs a process of this machine. */
export async function boundedV1<T,R>(items:readonly T[],width:number,task:(item:T)=>Promise<R>):Promise<R[]>{
 const results:R[]=[];
 let next=0;
 await Promise.all(Array.from({length:Math.min(width,items.length)},async()=>{while(next<items.length){const index=next++;results[index]=await task(items[index]!);}}));
 return results;
}

export const originsV1=(store:string):string[]=>entries(join(store,"v1","origins"));

/** 📒️ The source puts of all origins that arrived since the cursor; a segment older than the lookback is skipped unread. */
export function journalPutsV1(store:string,cursor:Record<string,number>,sinceMs:number,wanted:RegExp=SOURCE):PutV1[]{
 const puts:PutV1[]=[];
 for(const origin of originsV1(store))for(const name of entries(join(store,"v1","origins",origin,"segments")).sort()){
  if(!name.endsWith(".jsonl"))continue;
  const file=join(store,"v1","origins",origin,"segments",name),key=`${origin}/${name}`,known=cursor[key]??0;
  let bytes:Buffer;
  try{const stats=statSync(file);if(stats.size<=known||stats.mtimeMs<sinceMs)continue;bytes=readFileSync(file).subarray(known);}catch{continue;}
  const end=bytes.lastIndexOf(10);
  if(end<0)continue;
  cursor[key]=known+end+1;
  for(const line of bytes.subarray(0,end).toString("utf8").split("\n")){
   let event:any;
   try{event=JSON.parse(line);}catch{continue;}
   if((event?.operation!=="put"&&event?.operation!=="delete")||!wanted.test(event.path)||excludedPathV1(event.path)||Number(String(event.hlc).split("-")[0])<sinceMs)continue;
   puts.push({origin,hlc:event.hlc,path:event.path,sha256:event.sha256,...(event.set?{set:event.set}:{}),...(event.operation==="delete"?{deleted:true}:{})});
  }
 }
 return puts.sort((a,b)=>a.hlc.localeCompare(b.hlc));
}

export function loadStateV1(world:GuardWorldV1):GuardStateV1{
 try{return JSON.parse(readFileSync(join(world.state,"state.json"),"utf8")) as GuardStateV1;}catch{return{cursor:{},pending:{},findings:{},unasked:[],senders:{},blockedAtMs:0};}
}

const keyOf=(missing:MissingV1):string=>shaV1(JSON.stringify([missing.kind,missing.path,missing.names,missing.importer])).slice(0,16);
const workspaceOf=(world:GuardWorldV1,manifest:string):string=>{
 for(let folder=dirname(manifest);folder!=="."&&folder!=="";folder=dirname(folder))if(/^\[workspace\]/mu.test(readable(join(world.root,folder,"Cargo.toml"))??""))return`${folder}/Cargo.toml`;
 return"Cargo.toml";
};

function bare(key:string,row:{missing:MissingV1;sinceMs:number;put:PutV1|null}):FindingV1{
 const{missing,put}=row,text=messageV1(missing.kind,{importer:missing.importer,path:missing.path,names:missing.names.join(", ")});
 if(put){const sent=messageV1("sent-by",{origin:put.origin,time:new Date(Number(put.hlc.split("-")[0])).toISOString()});text.en+=` ${sent.en}`;text.de+=` ${sent.de}`;}
 return{key,missing,sinceMs:row.sinceMs,put,holder:null,stage:null,message:text};
}

async function complete(world:GuardWorldV1,found:FindingV1,senders:readonly string[]):Promise<FindingV1>{
 const{key,missing,put}=found,view=liveViewV1(world.root),finding:FindingV1={...found,message:{...found.message}},text=finding.message;
 const say=(more:{en:string;de:string})=>{text.en+=` ${more.en}`;text.de+=` ${more.de}`;};
 if(missing.kind==="workspace-load")return finding;
 const origins=originsV1(world.store);
 const asked=[...new Set([...(put&&origins.includes(put.origin)?[put.origin]:[]),...senders,...origins])].slice(0,policy.askOrigins);
 const answers=await boundedV1(asked,policy.askParallel,async origin=>({origin,answer:await world.ask(origin,missing.path).catch(()=>undefined)}));
 const candidates:CandidateV1[]=answers.flatMap(({origin,answer})=>answer?[{origin,...answer}]:[]);
 const holder=holderOfV1(missing,candidates,view,world.facts);
 if(holder){
  const stage=join(world.state,key),live=view.text(missing.path),bases:Record<string,string|null>={[missing.path]:live===undefined?null:shaV1(live)};
  write(join(stage,"tree",missing.path),holder.text);
  if(live!==undefined)write(join(stage,"base",bases[missing.path]!),live);
  write(join(stage,"stage.json"),JSON.stringify({version:1,id:`missing-half-${key}`,lane:"agent",title:text.en,bases,deletes:[]},null,1));
  finding.holder={origin:holder.origin,sha256:shaV1(holder.text),writtenMs:holder.writtenMs};
  finding.stage=stage;
  say(messageV1("held-by",{origin:holder.origin,stage,key}));
  return finding;
 }
 say(messageV1("no-holder"));
 return finding;
}

/** 🪦️ The sources that may still name a deleted file: for a manifest the workspaces above it, else the sources in its folder and the two above. */
function namersOfV1(root:string,path:string):string[]{
 const found:string[]=[],manifest=path.endsWith("Cargo.toml");
 for(let folder=dirname(path),depth=0;folder!=="."&&(manifest||depth<3);folder=dirname(folder),depth++){
  if(manifest){if(/^\[workspace\]/mu.test(readable(join(root,folder,"Cargo.toml"))??""))found.push(`${folder}/Cargo.toml`);}
  else for(const name of entries(join(root,folder)))if(SOURCE.test(name))found.push(`${folder}/${name}`);
 }
 if(manifest&&existsSync(join(root,"Cargo.toml")))found.push("Cargo.toml");
 return found;
}

/** 🪢️ The manifests among the new puts whose content is being pushed back and forth, from the whole journals of the lookback. */
export function tugsV1(store:string,paths:readonly string[],sinceMs:number):TugV1[]{
 if(paths.length===0)return[];
 const wanted=new Set(paths),history=new Map<string,PutV1[]>();
 for(const put of journalPutsV1(store,{},sinceMs))if(wanted.has(put.path)&&!put.deleted)(history.get(put.path)??history.set(put.path,[]).get(put.path)!).push(put);
 const blob=(sha:string)=>readable(join(store,"v1","blobs",sha.slice(0,2),sha));
 return[...history].flatMap(([path,versions])=>tugOfWarV1(path,versions,blob)??[]);
}

export const tugMessageV1=(tug:TugV1)=>messageV1("tug-of-war",{path:tug.path,back:tug.back,other:tug.other,sha:tug.sha256.slice(0,8),times:String(tug.times),count:String(tug.lines.length),lines:tug.lines.slice(0,3).join(" | ")});

/** 🔁️ One look: new puts and the blocked promotion are checked against live; what stays missing for the settle time is completed and reported once. */
export async function tickV1(world:GuardWorldV1,settleMs:number=policy.settleMs):Promise<FindingV1[]>{
 const state=loadStateV1(world),now=world.now(),view=liveViewV1(world.root);
 const puts=journalPutsV1(world.store,state.cursor,now-policy.lookbackMs),byPath=new Map(puts.map(put=>[put.path,put])),blocked=world.blocked();
 const deleted=puts.filter(put=>byPath.get(put.path)===put&&put.deleted);
 for(const gone of deleted)for(const namer of namersOfV1(world.root,gone.path))if(!byPath.has(namer))byPath.set(namer,{...gone,path:namer});
 const changed=new Set([...byPath.keys(),...Object.values(state.pending).map(row=>row.missing.importer),...Object.values(state.findings).map(row=>row.missing.importer)]);
 if(blocked.atMs>state.blockedAtMs)for(const path of blocked.paths)changed.add(path);
 state.blockedAtMs=Math.max(state.blockedAtMs,blocked.atMs);
 for(const put of puts)if(!state.senders[put.path]?.includes(put.origin))(state.senders[put.path]??=[]).push(put.origin);
 const ignore=compileIgnoreV1(existsSync(join(world.root,".gitignore"))?readFileSync(join(world.root,".gitignore"),"utf8"):"");
 const rows=missingHalvesV1([...changed],view,world.facts).filter(row=>sharedV1(row.path,false,ignore));
 const manifests=new Set([...changed].filter(path=>path.endsWith("Cargo.toml")).map(path=>workspaceOf(world,path)));
 for(const manifest of manifests){
  if(rows.some(row=>row.path.endsWith("Cargo.toml")))break;
  const error=await world.loads(manifest);
  if(error!==null)rows.push({kind:"workspace-load",path:manifest,names:[error],importer:manifest});
 }
 const current=new Map(rows.map(row=>[keyOf(row),row]));
 for(const key of Object.keys(state.pending))if(!current.has(key))delete state.pending[key];
 for(const key of Object.keys(state.findings))if(!current.has(key))delete state.findings[key];
 for(const[key,missing]of current){
  if(state.findings[key])continue;
  const row=state.pending[key]??={missing,sinceMs:now,put:byPath.get(missing.importer)??null};
  if(now-row.sinceMs<settleMs)continue;
  state.findings[key]=bare(key,row);
  state.unasked.push(key);
  delete state.pending[key];
 }
 const save=()=>{
  write(join(world.state,"state.json"),JSON.stringify(state));
  write(join(world.state,"report.json"),JSON.stringify({version:1,atMs:world.now(),findings:Object.values(state.findings),machines:machinesV1(world.state)},null,1));
 };
 state.unasked=state.unasked.filter(key=>state.findings[key]);
 save();
 const completed:FindingV1[]=[];
 while(state.unasked.length>0&&completed.length<policy.completePerTick){
  const key=state.unasked.shift()!,found=state.findings[key]!;
  state.findings[key]=await complete(world,found,state.senders[found.missing.path]??[]);
  completed.push(state.findings[key]!);
  save();
 }
 for(const[origin,found]of Map.groupBy(completed,finding=>finding.put?.origin??"?"))await world.report(origin,found);
 const findings=Object.values(state.findings);
 save();
 return findings;
}

export type MachineV1={origin:string;receiveOnly:boolean;lastPutMs:number|null;files:EntryV1[];folders:number;complete:boolean};
export type ListingV1={folder:string;files:EntryV1[];folders:string[]};
/** 🔭️ What the slow pass asks a worker: whether its replica is receive-only, and the entries of some folders. */
export type SweepWorldV1={root:string;store:string;state:string;now():number;receiveOnly(origin:string):Promise<boolean|undefined>;list(origin:string,folders:string[]):Promise<ListingV1[]>};

function putTimesV1(store:string,origin:string):{times:Map<string,number>;last:number|null}{
 const times=new Map<string,number>();
 let last:number|null=null;
 for(const name of entries(join(store,"v1","origins",origin,"segments")).sort())for(const line of (readable(join(store,"v1","origins",origin,"segments",name))??"").split("\n")){
  let event:any;
  try{event=JSON.parse(line);}catch{continue;}
  const at=Number(String(event?.hlc).split("-")[0]);
  if(event?.path===undefined||!Number.isFinite(at))continue;
  times.set(event.path,at);
  last=Math.max(last??0,at);
 }
 return{times,last};
}

/** 🧹️ One budgeted pass over one worker: it goes on where the last pass stopped, keeps what it found and starts over after the last folder. */
export async function sweepV1(world:SweepWorldV1,origin:string,budget:number=policy.sweepFolders):Promise<MachineV1>{
 type Cursor={queue:string[];files:Record<string,EntryV1>;folders:number;complete:boolean};
 const file=join(world.state,"sweep",`${origin}.json`),{times,last}=putTimesV1(world.store,origin);
 let cursor:Cursor;
 try{cursor=JSON.parse(readFileSync(file,"utf8")) as Cursor;}catch{cursor={queue:[...policy.sweepRoots],files:{},folders:0,complete:false};}
 if(cursor.queue.length===0)cursor={...cursor,queue:[...policy.sweepRoots],folders:0};
 const live=(path:string)=>{try{const stats=statSync(join(world.root,path));return{bytes:stats.size,writtenMs:stats.mtimeMs};}catch{return undefined;}};
 let spent=0;
 while(cursor.queue.length>0&&spent<budget){
  const asked=cursor.queue.slice(0,12),rows=await world.list(origin,asked);
  if(rows.length===0)break;
  const answered=new Set(rows.map(row=>row.folder));
  cursor.queue=[...cursor.queue.filter(folder=>!answered.has(folder)),...rows.flatMap(row=>row.folders).filter(folder=>!excludedPathV1(folder))];
  for(const path of Object.keys(cursor.files))if(answered.has(dirname(path)))delete cursor.files[path];
  for(const row of rows)for(const entry of unpublishedV1(row.files,live,path=>times.get(path),world.now()))cursor.files[entry.path]=entry;
  spent+=rows.length;
  cursor.folders+=rows.length;
 }
 cursor.complete||=cursor.queue.length===0;
 write(file,JSON.stringify(cursor));
 const files=unpublishedV1(Object.values(cursor.files),live,path=>times.get(path),world.now());
 return{origin,receiveOnly:(await world.receiveOnly(origin))===true,lastPutMs:last,files,folders:cursor.folders,complete:cursor.complete};
}

/** 🗣️ The lines of the fleet's machines: who publishes nothing and who holds unsent files. */
export function machineMessagesV1(machines:readonly MachineV1[]):{en:string;de:string}[]{
 const at=(ms:number|null)=>ms===null?"?":new Date(ms).toISOString();
 return machines.flatMap(machine=>{
  const lines=machine.receiveOnly?[messageV1("receive-only",{origin:machine.origin,time:at(machine.lastPutMs)})]:[],oldest=machine.files[0];
  if(!oldest)return lines;
  const coverage=messageV1(machine.complete?"coverage-all":"coverage-part",{count:String(machine.folders)}),values={origin:machine.origin,count:String(machine.files.length),path:oldest.path,time:at(oldest.writtenMs)};
  return[...lines,{en:messageV1("unpublished",{...values,coverage:coverage.en}).en,de:messageV1("unpublished",{...values,coverage:coverage.de}).de}];
 });
}

export function machinesV1(state:string):MachineV1[]{
 try{return JSON.parse(readFileSync(join(state,"machines.json"),"utf8")) as MachineV1[];}catch{return[];}
}

/** 🕐️ The slow pass over all workers, at most once per sweep interval. */
export async function sweepAllV1(world:SweepWorldV1,force=false):Promise<MachineV1[]>{
 const file=join(world.state,"machines.json");
 if(!force&&existsSync(file)&&world.now()-statSync(file).mtimeMs<policy.sweepEveryMs)return machinesV1(world.state);
 const machines=await boundedV1(originsV1(world.store),policy.askParallel,origin=>sweepV1(world,origin).catch(()=>undefined));
 const found=machines.filter(machine=>machine!==undefined);
 write(file,JSON.stringify(found));
 return found;
}

export type NewFolderV1={origin:string;path:string;files:number};
export type FolderMemoryV1={cursor:Record<string,number>;journaled:Set<string>;candidates:Map<string,Set<string>>;waiting:Record<string,Record<string,number>>;found:Map<string,NewFolderV1>};
export const folderMemoryV1=():FolderMemoryV1=>({cursor:{},journaled:new Set(),candidates:new Map(),waiting:{},found:new Map()});

/** 🗂️ One step of the new-folder sign: it lists, on one worker, the folders around its latest puts and keeps the subfolders that neither live nor a journal knows. */
export async function folderStepV1(world:SweepWorldV1,memory:FolderMemoryV1):Promise<NewFolderV1[]>{
 const now=world.now();
 for(const put of journalPutsV1(world.store,memory.cursor,now-policy.lookbackMs,/./u)){
  for(let folder=dirname(put.path);folder!=="."&&!memory.journaled.has(folder);folder=dirname(folder))memory.journaled.add(folder);
  const near=memory.candidates.get(put.origin)??new Set<string>();
  for(const folder of[dirname(put.path),dirname(dirname(put.path))])if(folder!=="."){near.delete(folder);near.add(folder);}
  memory.candidates.set(put.origin,new Set([...near].slice(-policy.folderCandidates)));
 }
 const known=(path:string)=>memory.journaled.has(path)||existsSync(join(world.root,path));
 for(const[path]of memory.found)if(known(path))memory.found.delete(path);
 const next=memory.candidates.entries().next().value;
 if(!next)return[...memory.found.values()];
 const[origin,folders]=next;
 memory.candidates.delete(origin);
 if((await world.receiveOnly(origin))!==true){
  const listed=(await world.list(origin,[...folders])).flatMap(row=>row.folders).filter(path=>!excludedPathV1(path)&&policy.sweepRoots.some(root=>path.startsWith(`${root}/`)));
  const seen=memory.waiting[origin]??{},step=newFoldersV1([...new Set([...listed,...Object.keys(seen)])],known,seen,now,policy.newFolderQuietMs);
  memory.waiting[origin]=step.waiting;
  for(const row of step.mature.length===0?[]:await world.list(origin,step.mature)){
   delete memory.waiting[origin]![row.folder];
   const files=row.files.filter(file=>now-file.writtenMs<policy.lookbackMs).length+row.folders.filter(path=>!excludedPathV1(path)).length;
   if(files>0)memory.found.set(row.folder,{origin,path:row.folder,files});
  }
  if(Object.keys(memory.waiting[origin]!).length>0)memory.candidates.set(origin,folders);
 }
 return[...memory.found.values()];
}

/** 📌️ The explicit placement of one staged half: refused when live moved, the bytes are not the author's any more, or they do not add what is missing. */
export async function placeV1(world:GuardWorldV1,key:string):Promise<{placed:boolean;message:{en:string;de:string}}>{
 const finding=loadStateV1(world).findings[key];
 if(!finding?.stage||!finding.holder)return{placed:false,message:messageV1("no-holder")};
 const{missing,holder}=finding,view=liveViewV1(world.root),staged=readFileSync(join(finding.stage,"tree",missing.path),"utf8");
 const bases=(JSON.parse(readFileSync(join(finding.stage,"stage.json"),"utf8")) as{bases:Record<string,string|null>}).bases;
 const answer=await world.ask(holder.origin,missing.path),live=view.text(missing.path);
 const refusal=placementRefusalV1({missing,baseSha:bases[missing.path]??null,liveSha:live===undefined?null:shaV1(live),stagedSha:shaV1(staged),authorSha:answer?shaV1(answer.text):null,staged},view,world.facts);
 if(refusal)return{placed:false,message:messageV1(refusal)};
 write(join(world.root,missing.path),staged);
 return{placed:true,message:messageV1("placed",{path:missing.path,origin:holder.origin})};
}

export const reportExistsV1=(state:string):boolean=>existsSync(join(state,"report.json"));
