/** 🗄️ One pass of the hub over what the journals gained: each suspicious put and each put on a file of the tools is judged once; names and exports are compared for the suspicious ones only. Contents are read only for the pair judged; the tool check and the search for importers run beside the pass, each with its own time limit; in act mode only a put that breaks the tools is answered by the head before it.
 * @see ../🟦️.ts
 * @see ../📒️journal/🟦️.ts */
import {createHash} from "node:crypto";
import {chmodSync,existsSync,lstatSync,mkdirSync,readdirSync,readFileSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {blobPathV1} from "../../../📒️journal/🟦️.ts";
import {settleReservedV1} from "../../⚖️settle/🟦️.ts";
import {ARRIVAL_POLICY_V1,arrivalLostNamesV1,arrivalSuspiciousV1,arrivalTestPathV1,arrivalTextV1,arrivalVerdictV1,type ArrivalGoneV1,type ArrivalVerdictV1} from "../🟦️.ts";
import type {ArrivalEventV1,ArrivalJournalV1} from "../📒️journal/🟦️.ts";

export type ArrivalRowV1=Readonly<{version:1;atMs:number;hlc:string;sender:string;path:string;base:string|null;before:string;after:string;verdict:ArrivalVerdictV1;added:number;absent:readonly string[];gone:readonly ArrivalGoneV1[];findings:readonly string[];burst:readonly string[];acts:boolean;headBaseMissing?:"none-named"|"not-readable"}>;
export type ArrivalPortsV1=Readonly<{root:string;store:string;origin:string;journal:ArrivalJournalV1;act:boolean|(()=>boolean);now:()=>number;checkMilliseconds?:number;
 reaches(path:string):boolean;check(path:string,content:Uint8Array,signal:AbortSignal):Promise<readonly string[]>;gone(path:string,head:Uint8Array,put:Uint8Array,signal:AbortSignal):Promise<Readonly<{importers:Readonly<Record<string,readonly string[]>>;complete:boolean}>>;
 log(row:ArrivalRowV1):void;report(path:string,en:string,de:string):Promise<boolean>;notify(to:string,key:string,en:string,de:string):Promise<"sent"|"already"|"unreachable">;second(clock:string,files:Readonly<Record<string,Uint8Array>>):string;reserved?:(path:string)=>boolean}>;
type AskedV1={done:boolean;after?:readonly string[];before?:readonly string[];importers?:Readonly<Record<string,readonly string[]>>;unchecked:boolean};
export type ArrivalStateV1={sinceMs:number;done:Set<string>;queue:ArrivalEventV1[];asked:Map<string,AskedV1>;turn:Promise<unknown>;recent:Map<string,Readonly<{path:string;sha256:string;atMs:number}>[]>};

/** 🧠️ The state of the pass: what was judged, kept in the checkout; without one, puts from `sinceMs` on are judged. */
export function arrivalStateV1(root:string,sinceMs:number):ArrivalStateV1{
 let kept:{sinceMs?:number;done?:string[]}={};
 try{kept=JSON.parse(readFileSync(join(root,".cache","f","groups","arrival","state.json"),"utf8")) as typeof kept;}catch{}
 return{sinceMs:kept.sinceMs??sinceMs,done:new Set(kept.done),queue:[],asked:new Map(),turn:Promise.resolve(),recent:new Map()};
}

export function arrivalTakesV1(root:string):boolean{
 try{return (JSON.parse(readFileSync(join(root,ARRIVAL_POLICY_V1.switchPath),"utf8")) as {mode?:string}).mode==="act";}catch{return false;}
}

const hashOf=(bytes:Uint8Array):string=>createHash("sha256").update(bytes).digest("hex");
const msOf=(hlc:string):number=>Number(hlc.slice(0,13));
function contentV1(store:string,sha256:string|null|undefined):Buffer|undefined{
 if(!sha256)return undefined;
 try{const file=blobPathV1(store,sha256);return statSync(file).size<=ARRIVAL_POLICY_V1.maximumFileBytes?readFileSync(file):undefined;}catch{return undefined;}
}

/** 🏘️ The other files of the folder of `path` and of its parent, as they are on live. */
function neighboursV1(root:string,path:string):readonly string[]{
 const folder=dirname(path),texts:string[]=[];
 for(const place of [...new Set([folder,dirname(folder)])]){
  let entries:{name:string;isFile():boolean}[];
  try{entries=readdirSync(join(root,place),{withFileTypes:true});}catch{continue;}
  for(const entry of entries){
   const other=place==="."?entry.name:`${place}/${entry.name}`;
   if(!entry.isFile()||other===path||texts.length>=ARRIVAL_POLICY_V1.maximumNeighbours)continue;
   try{if(statSync(join(root,other)).size<=ARRIVAL_POLICY_V1.maximumFileBytes)texts.push(readFileSync(join(root,other),"utf8"));}catch{}
  }
 }
 return texts;
}

/** 🧺️ The other files the sender put within the burst that lie below the folder of `path` or name it by a relative literal. */
function burstV1(ports:ArrivalPortsV1,state:ArrivalStateV1,event:ArrivalEventV1):readonly string[]{
 const folder=event.path.slice(0,event.path.lastIndexOf("/")+1),at=msOf(event.hlc);
 return [...new Set((state.recent.get(event.origin)??[]).filter(other=>{
  if(other.path===event.path||Math.abs(other.atMs-at)>ARRIVAL_POLICY_V1.burstMilliseconds)return false;
  if(folder!==""&&other.path.startsWith(folder))return true;
  const text=contentV1(ports.store,other.sha256)?.toString("utf8")??"";
  return[...text.matchAll(/["'`](\.\.?\/[^"'`\n]*)["'`]/gu)].some(match=>join(dirname(other.path),match[1]!).replaceAll("\\","/")===event.path);
 }).map(other=>other.path))].sort();
}

/** 🙋️ Starts a question beside the pass, one at a time and each with its own time limit; one without an answer in time is `unchecked`. */
function askV1(state:ArrivalStateV1,key:string,limit:number,signal:AbortSignal|undefined,questions:readonly ((asked:AskedV1,stop:AbortSignal)=>Promise<void>)[]):AskedV1{
 let asked=state.asked.get(key);
 if(asked!==undefined)return asked;
 const started:AskedV1={done:false,unchecked:false};
 state.asked.set(key,started);
 state.turn=state.turn.then(async()=>{
  for(const question of questions){
   const control=new AbortController(),end=():void=>control.abort();
   let timer:ReturnType<typeof setTimeout>|undefined;
   signal?.addEventListener("abort",end,{once:true});
   try{await Promise.race([question(started,control.signal),new Promise<never>((_,reject)=>{timer=setTimeout(()=>{control.abort();reject(new Error("unchecked"));},limit);})]);}
   catch{started.unchecked=true;}
   finally{clearTimeout(timer);signal?.removeEventListener("abort",end);}
  }
  started.done=true;
 });
 return started;
}

/** 🔂️ One pass; it never waits for a check or a search. */
export async function arrivalPassV1(ports:ArrivalPortsV1,state:ArrivalStateV1,signal?:AbortSignal):Promise<void>{
 const{root,store}=ports,now=ports.now(),acts=typeof ports.act==="function"?ports.act():ports.act,reserved=ports.reserved??((path:string)=>settleReservedV1(path)||path===ARRIVAL_POLICY_V1.switchPath);
 let ignoreText="";try{ignoreText=readFileSync(join(root,".gitignore"),"utf8");}catch{}
 for(const event of await ports.journal.read(state.sinceMs,signal)){
  if(event.operation!=="put"||event.sha256===null||event.origin===ports.origin)continue;
  (state.recent.get(event.origin)??state.recent.set(event.origin,[]).get(event.origin)!).push({path:event.path,sha256:event.sha256,atMs:msOf(event.hlc)});
  const changed=event.head?.operation==="put"&&event.head.sha256!==null&&event.head.sha256!==event.sha256;
  if(!state.done.has(`${event.hlc}\0${event.path}`)&&changed&&(ports.reaches(event.path)||arrivalSuspiciousV1({path:event.path,origin:event.origin,hub:ports.origin,operation:event.operation,sha256:event.sha256,baseKnown:event.baseKnown,head:event.head,ignoreText})))state.queue.push(event);
 }
 const waiting:ArrivalEventV1[]=[];
 for(const event of state.queue){
  signal?.throwIfAborted();
  const{path,head}=event,put=contentV1(store,event.sha256),before=contentV1(store,head!.sha256);
  if(put===undefined||before===undefined){if(now-msOf(event.hlc)<ARRIVAL_POLICY_V1.contentMilliseconds)waiting.push(event);continue;}
  const suspicious=arrivalSuspiciousV1({path,origin:event.origin,hub:ports.origin,operation:event.operation,sha256:event.sha256,baseKnown:event.baseKnown,head,ignoreText}),script=suspicious&&/\.(?:ts|tsx|mts|js|mjs)$/u.test(path),concerned=ports.reaches(path);
  if(concerned&&now-msOf(event.hlc)<ARRIVAL_POLICY_V1.completeMilliseconds){waiting.push(event);continue;}
  let asked:AskedV1|undefined;
  if(concerned||script){
   asked=askV1(state,`${path}\0${head!.sha256}\0${event.sha256}`,ports.checkMilliseconds??ARRIVAL_POLICY_V1.checkMilliseconds,signal,[
    ...script?[async(row:AskedV1,stop:AbortSignal)=>{const found=await ports.gone(path,before,put,stop);row.importers=found.importers;if(!found.complete)row.unchecked=true;}]:[],
    ...concerned?[async(row:AskedV1,stop:AbortSignal)=>{row.after=await ports.check(path,put,stop);},async(row:AskedV1,stop:AbortSignal)=>{row.before=await ports.check(path,before,stop);}]:[]]);
   if(!asked.done){waiting.push(event);continue;}
  }
  const used=Object.entries(asked?.importers??{}).filter(([,importers])=>importers.length>0).map(([name,importers]):ArrivalGoneV1=>({name,importers:importers.slice(0,ARRIVAL_POLICY_V1.shownImporters),testsOnly:importers.every(arrivalTestPathV1)}));
  const own=suspicious?contentV1(store,head!.base):undefined,names=own===undefined?{added:0,absent:[] as readonly string[],lost:false}:arrivalLostNamesV1(own.toString("utf8"),before.toString("utf8"),put.toString("utf8"),neighboursV1(root,path));
  const verdict=arrivalVerdictV1({after:asked?.after,before:asked?.before,gone:used,headBaseKnown:!suspicious||own!==undefined,lost:names.lost,unchecked:asked?.unchecked===true});
  const findings=asked?.after&&asked.before?asked.after.filter(finding=>!asked!.before!.includes(finding)):[],burst=verdict==="fine"?[]:burstV1(ports,state,event),mark=`${event.hlc}\0${path}`;
  const row:ArrivalRowV1={version:1,atMs:now,hlc:event.hlc,sender:event.origin,path,base:event.base,before:head!.sha256!,after:event.sha256!,verdict,added:names.added,absent:names.absent.slice(0,ARRIVAL_POLICY_V1.shownLines),gone:used,findings,burst,acts,...suspicious&&own===undefined?{headBaseMissing:head!.base===null?"none-named" as const:"not-readable" as const}:{}};
  ports.log(row);
  state.done.add(mark);
  if(verdict==="fine"||verdict==="unchecked")continue;
  const values={path,sender:event.origin,before:row.before,after:row.after,copy:blobPathV1(store,row.before),names:[...used.map(found=>found.name),...names.absent].slice(0,5).join(", ")||"-",finding:findings[0]??"-",burst:burst.join(", ")||"-",verdict};
  if(verdict==="breaks-tools"){const text=arrivalTextV1("breaks",values);await ports.report(path,text.en,text.de);}
  if(!acts)continue;
  let kept=values.copy;
  if(verdict==="breaks-tools"){
   const files={head:before,put},folder=join(root,".cache","f","groups","arrival",event.hlc),target=join(root,path);
   try{mkdirSync(folder,{recursive:true});for(const[name,bytes]of Object.entries(files))if(!existsSync(join(folder,name)))writeFileSync(join(folder,name),bytes);kept=ports.second(event.hlc,files);}catch{continue;}
   if(!reserved(path))try{
    if(lstatSync(target).isFile()&&hashOf(readFileSync(target))===row.after){
     const temporary=`${target}.arrival-${process.pid}.tmp`;
     writeFileSync(temporary,before);
     if(process.platform!=="win32")chmodSync(temporary,lstatSync(target).mode&0o777);
     if(hashOf(readFileSync(target))===row.after)renameSync(temporary,target);else rmSync(temporary,{force:true});
    }
   }catch{}
  }
  const text=arrivalTextV1(verdict==="breaks-tools"?"restored":"lost",{...values,copy:kept});
  await ports.notify(event.origin,`arrival-${hashOf(Buffer.from(mark)).slice(0,24)}`,text.en,text.de);
 }
 state.queue=waiting;
 for(const[origin,rows]of state.recent)state.recent.set(origin,rows.filter(row=>now-row.atMs<=ARRIVAL_POLICY_V1.lateMilliseconds));
 state.sinceMs=Math.max(state.sinceMs,Math.min(now-ARRIVAL_POLICY_V1.lateMilliseconds,...waiting.map(event=>msOf(event.hlc))));
 for(const mark of state.done)if(msOf(mark)<state.sinceMs)state.done.delete(mark);
 const folder=join(root,".cache","f","groups","arrival");
 mkdirSync(folder,{recursive:true});writeFileSync(join(folder,"state.tmp"),JSON.stringify({sinceMs:state.sinceMs,done:[...state.done]}));renameSync(join(folder,"state.tmp"),join(folder,"state.json"));
}
