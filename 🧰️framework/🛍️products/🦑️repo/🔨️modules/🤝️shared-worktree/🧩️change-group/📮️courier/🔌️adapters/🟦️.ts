/** 🔌️ The courier on this machine: git (index, scan, committed history), the fleet journals, the other machines over the closed mesh verb `read`, and the loop of the worker or hub part.
 * @see ../👷️worker/🟦️.ts
 * @see ../🗄️hub/🟦️.ts */
import {createHash} from "node:crypto";
import {appendFileSync,mkdirSync,readdirSync,readFileSync,renameSync,watch,writeFileSync} from "node:fs";
import {setPriority} from "node:os";
import {dirname,join} from "node:path";
import {typescriptFactsV1} from "../../../🧩️missing-half/🔌️adapters/🟦️.ts";
import {missingHalvesV1} from "../../../🧩️missing-half/🟦️.ts";
import {readAttestationsV1,readRetirementsV1} from "../../../🩺️attest/🟦️.ts";
import {replaceOriginFileV1,storePathsV1} from "../../../📒️journal/🟦️.ts";
import {agentMeshPortsV1,sendKeyedAgentMessageV1} from "../../../../📮️agent-mesh/🛰️service/🟦️.ts";
import {journalIndexV1} from "../../📇️journal-index/🟦️.ts";
import {courierModeV1} from "../🎚️switch/🟦️.ts";
import {COURIER_POLICY_V1,courierAbsenceV1,courierAskV1,courierExcuseV1,courierTextV1,type CourierExcuseV1,type CourierSayV1} from "../🟦️.ts";
import {courierStateV1,courierWorkerTurnV1,type CourierWorkerV1} from "../👷️worker/🟦️.ts";
import {courierHubStateV1,courierHubTurnV1,courierTakesV1,type CourierHubV1,type CourierJudgedV1,type CourierPeerV1} from "../🗄️hub/🟦️.ts";

const environment=():Record<string,string>=>Object.fromEntries(Object.entries(process.env).filter((row):row is [string,string]=>row[1]!==undefined&&!row[0].startsWith("GIT_")));

async function commandV1(command:readonly string[],cwd:string,options:Readonly<{input?:string;milliseconds:number;signal?:AbortSignal;nice?:boolean}>):Promise<Buffer|undefined>{
 const signal=AbortSignal.any([AbortSignal.timeout(options.milliseconds),...options.signal?[options.signal]:[]]);
 try{
  const child=Bun.spawn([...command],{cwd,env:environment(),stdin:options.input===undefined?"ignore":new Blob([options.input]),stdout:"pipe",stderr:"ignore",signal,windowsHide:true});
  if(options.nice)try{setPriority(child.pid,19);}catch{}
  const[out,code]=await Promise.all([new Response(child.stdout).arrayBuffer(),child.exited]);
  return code===0&&!signal.aborted?Buffer.from(out):undefined;
 }catch{return undefined;}
}

/** 🌿️ The read-only git questions of the courier. */
export function courierGitV1(root:string){
 const git=(words:readonly string[],more:Readonly<{signal?:AbortSignal;nice?:boolean;milliseconds?:number;patterns?:boolean}>={}):Promise<Buffer|undefined>=>commandV1(["git","--no-optional-locks",...(more.patterns?[]:["--literal-pathspecs"]),"-C",root,...words],root,{milliseconds:COURIER_POLICY_V1.gitMilliseconds,...more});
 const list=(out:Buffer):string[]=>out.toString("utf8").split("\0").filter(path=>path!=="");
 const chunks=<T>(rows:readonly T[]):T[][]=>Array.from({length:Math.ceil(rows.length/200)},(_,at)=>rows.slice(at*200,(at+1)*200));
 return{
  async untracked(paths:readonly string[],signal?:AbortSignal):Promise<readonly string[]>{
   const tracked=new Set<string>();
   for(const part of chunks(paths)){const out=await git(["ls-files","-z","--",...part],{signal});if(out===undefined)return [];for(const path of list(out))tracked.add(path);}
   return paths.filter(path=>!tracked.has(path));
  },
  async scan(signal?:AbortSignal):Promise<readonly string[]>{
   const out=await git(["ls-files","--others","--exclude-standard","-z"],{signal,nice:true,milliseconds:10*COURIER_POLICY_V1.gitMilliseconds});
   return out===undefined?[]:list(out);
  },
  async committed(files:readonly Readonly<{path:string;bytes:Uint8Array}>[],signal?:AbortSignal):Promise<ReadonlySet<string>|undefined>{
   const found=new Set<string>();
   for(const part of chunks(files)){
    const out=await git(["log","--all","--no-renames","--raw","--no-abbrev","-z","--format=","--",...part.map(file=>file.path)],{signal,nice:true});
    if(out===undefined)return undefined;
    const blobs=new Map(part.map(file=>[file.path,createHash("sha1").update(`blob ${file.bytes.length}\0`).update(file.bytes).digest("hex")])),fields=out.toString("utf8").split("\0");
    for(let at=0;at+1<fields.length;at++){
     const row=fields[at]!.replace(/^\n+/u,"");
     if(!row.startsWith(":"))continue;
     const[,,,blob,status]=row.split(" "),path=fields[++at]!;
     if(status==="D"||blobs.get(path)===blob)found.add(path);
    }
   }
   return found;
  },
  async naming(paths:readonly string[],signal?:AbortSignal):Promise<ReadonlyMap<string,readonly string[]>>{
   const stemOf=(path:string):string=>{const parts=path.split("/"),name=parts.at(-1)!,stem=name.replace(/\.[^.]+$/u,"");return name==="Cargo.toml"||["index","mod","lib","🟦️","🦀️"].includes(stem)?`${parts.at(-2)??""}/${stem==="Cargo"?"":stem}`:`/${stem}`;};
   const out=await git(["grep","--untracked","-z","-l","-F",...[...new Set(paths.map(stemOf))].flatMap(word=>["-e",word]),"--","*.ts","*.tsx","*.rs","*Cargo.toml"],{signal,nice:true,patterns:true});
   const result=new Map<string,string[]>(paths.map(path=>[path,[]])),wanted=new Set(paths);
   const view={text:(path:string)=>{if(wanted.has(path))return undefined;try{return readFileSync(join(root,path),"utf8");}catch{return undefined;}}};
   for(const importer of out===undefined?[]:list(out))for(const missing of missingHalvesV1([importer],view,typescriptFactsV1))for(const path of [missing.path,`${missing.path}.ts`,`${missing.path}.tsx`,`${missing.path}/index.ts`,`${missing.path}/🟦️.ts`])if(wanted.has(path)&&importer!==path)result.get(path)!.push(importer);
   return result;
  }
 };
}

/** 📬️ One question of the verb `read`, its `rest` (what the byte bound of a call left out) asked again as long as every answer brings something. */
export async function courierReadV1<R>(paths:readonly string[],call:(paths:readonly string[])=>Promise<{rows?:R[];rest?:string[]}|undefined>):Promise<readonly R[]|undefined>{
 const rows:R[]=[];
 let left=paths;
 while(left.length>0){
  const answer=await call(left);
  if(answer?.rows===undefined)return rows.length===0?undefined:rows;
  rows.push(...answer.rows);
  const rest=answer.rest??[];
  if(rest.length>=left.length)break;
  left=rest;
 }
 return rows;
}

/** 📂️ The names of folders of one machine by its verb `listing`: asked in parts, what comes back as `rest` again; names arrive percent-encoded. A folder that was not listed has no entry. */
export async function courierListingV1(folders:readonly string[],call:(input:{dirs:readonly string[]})=>Promise<{rows?:{dir:string;entries?:[string,...unknown[]][]}[];rest?:(string|{dir:string})[];truncated?:string[]}|undefined>):Promise<ReadonlyMap<string,readonly string[]>>{
 const found=new Map<string,readonly string[]>(),plain=(text:string):string=>{try{return decodeURIComponent(text);}catch{return text;}};
 let left=[...folders];
 while(left.length>0){
  const part=left.slice(0,COURIER_POLICY_V1.meshDirectories),answer=await call({dirs:part});
  if(answer?.rows===undefined)break;
  const truncated=new Set((answer.truncated??[]).map(plain)),rest=(answer.rest??[]).map(row=>plain(typeof row==="string"?row:row.dir));
  for(const row of answer.rows){const dir=plain(row.dir);if(row.entries!==undefined&&!truncated.has(dir))found.set(dir,row.entries.map(entry=>plain(entry[0])));}
  left=[...left.slice(part.length),...rest.length<part.length?rest:[]];
 }
 return found;
}

/** 🧺️ The bytes of files of one machine, `null` where it has none; a file it does not say about has no entry. */
export async function courierWorkerFilesV1(root:string,machine:string,paths:readonly string[],signal?:AbortSignal):Promise<ReadonlyMap<string,Uint8Array|null>>{
 const call=async(verb:string,input:unknown):Promise<any>=>{const out=await commandV1(["repo","fleet","mesh","call",machine,verb,"--input=-"],root,{input:JSON.stringify(input),signal,milliseconds:COURIER_POLICY_V1.meshMilliseconds});if(out===undefined)return undefined;try{const text=out.toString("utf8");return JSON.parse(text.slice(text.indexOf("{"))).result;}catch{return undefined;}};
 const found=new Map<string,Uint8Array|null>(),rows=await courierAskV1<{path:string;error?:string;base64?:string;sha256?:string}>(paths,part=>courierReadV1(part,left=>call("read",{paths:left})));
 for(const row of rows.values()){if(row.error==="missing")found.set(row.path,null);else if(row.sha256!==undefined)found.set(row.path,Buffer.from(row.base64??"","base64"));}
 for(const[path,state]of await courierAbsenceV1([...rows.values()].filter(row=>row.error==="refused").map(row=>row.path),folders=>courierListingV1(folders,input=>call("listing",input))))if(state==="absent")found.set(path,null);
 return found;
}

/** 🕸️ Asks every other machine of the mesh once about all paths, through `repo fleet mesh`; a machine that is not reachable or does not answer is returned without files. */
export async function courierMeshV1(root:string,origin:string,paths:readonly string[],signal?:AbortSignal,skip?:(machine:string,path:string)=>boolean):Promise<readonly CourierPeerV1[]>{
 const ask=async(words:readonly string[],input?:string):Promise<any>=>{const out=await commandV1(["repo","fleet","mesh",...words],root,{input,signal,milliseconds:COURIER_POLICY_V1.meshMilliseconds});if(out===undefined)return undefined;try{const text=out.toString("utf8");return JSON.parse(text.slice(text.indexOf("{")));}catch{return undefined;}};
 const reach=await ask(["reach","--json"]) as {rows:{originId:string;cause:string}[]}|undefined;
 if(reach===undefined)return [{machine:"mesh",files:undefined}];
 const peers=reach.rows.filter(row=>row.originId!==origin),answers:CourierPeerV1[]=[];
 let next=0;
 await Promise.all(Array.from({length:COURIER_POLICY_V1.meshWidth},async()=>{
  for(let at=next++;at<peers.length;at=next++){
   const{originId,cause}=peers[at]!,files=new Map<string,string|null>(),contents=new Map<string,Uint8Array>(),wanted=paths.filter(path=>skip?.(originId,path)!==true),refuses=new Set<string>();
   let until=Date.now()+COURIER_POLICY_V1.meshMachineMilliseconds;
   const call=async(verb:string,input:unknown):Promise<any>=>Date.now()>until||signal?.aborted?undefined:(await ask(["call",originId,verb,"--input=-"],JSON.stringify(input)))?.result;
   if(cause==="reachable"&&wanted.length>0){
    const rows=await courierAskV1<{path:string;error?:string;sha256?:string;base64?:string}>(wanted,async part=>courierReadV1(part,paths=>call("read",{paths})));
    for(const row of rows.values()){
     if(row.error==="missing")files.set(row.path,null);
     else if(row.sha256!==undefined){files.set(row.path,row.sha256);contents.set(row.path,Buffer.from(row.base64??"","base64"));}
    }
    const refused=[...rows.values()].filter(row=>row.error==="refused").map(row=>row.path);
    until=Date.now()+COURIER_POLICY_V1.meshMachineMilliseconds;
    for(const[path,state]of await courierAbsenceV1(refused,folders=>courierListingV1(folders,input=>call("listing",input))))if(state==="absent")files.set(path,null);else if(state==="present")refuses.add(path);
   }
   answers.push({machine:originId,files:cause==="reachable"?files:undefined,contents,refuses});
  }
 }));
 return answers.sort((left,right)=>left.machine<right.machine?-1:1);
}

/** ♻️ Keeps the answer of a costly question for the same input for `rememberMilliseconds`; an answer that is not one is never kept. */
function rememberedV1<I,O>(ask:(input:I,signal?:AbortSignal)=>Promise<O>,key:(input:I)=>string):(input:I,signal?:AbortSignal)=>Promise<O>{
 let held:Readonly<{key:string;atMs:number;answer:O}>|undefined;
 return async(input,signal)=>{
  const wanted=key(input);
  if(held?.key===wanted&&Date.now()-held.atMs<COURIER_POLICY_V1.rememberMilliseconds)return held.answer;
  const answer=await ask(input,signal);
  held=answer===undefined?undefined:{key:wanted,atMs:Date.now(),answer};
  return answer;
 };
}

/** 🪦️ The excuses of machines that cannot be asked, from the retirement records, the mesh roster and the attestations of the store. */
export async function courierStandingV1(store:string,machines:readonly string[],nowMs:number):Promise<ReadonlyMap<string,CourierExcuseV1>>{
 const[retired,attested]=await Promise.all([readRetirementsV1(store),readAttestationsV1(store)]);
 let enrolled:ReadonlySet<string>|undefined;
 try{enrolled=new Set(readdirSync(join(storePathsV1(store).root,"fleet","mesh","roster")).flatMap(name=>name.endsWith(".json")?[name.slice(0,-5)]:[]));}catch{}
 return new Map(machines.flatMap(machine=>{const why=courierExcuseV1({enrolled:enrolled?.has(machine)??true,retired:retired[machine]!==undefined&&retired[machine]!.retired!==false,attestedMs:attested[machine]?.wallMs},nowMs);return why===undefined?[]:[[machine,why] as const];}));
}

/** 🏗️ The hub part bound to this checkout, store and mesh. Git and the names are asked again only for other rows or after a while, the other machines only about what no remembered answer covers. */
export function courierHubPortsV1(root:string,store:string,origin:string,say:CourierSayV1,log:(row:CourierJudgedV1)=>void):CourierHubV1{
 const git=courierGitV1(root);
 const record=(group:object):void=>{const file=join(root,"🗑️generated","courier",`${origin}.groups.jsonl`);mkdirSync(dirname(file),{recursive:true});appendFileSync(file,`${JSON.stringify({version:1,atMs:Date.now(),...group})}\n`);};
 return{root,store,origin,say,log,record,worker:(machine,paths)=>courierWorkerFilesV1(root,machine,paths),notify:(to,key,en,de)=>sendKeyedAgentMessageV1(agentMeshPortsV1(root,store,origin),{to,key,en,de,session:null}),journal:journalIndexV1(store,{horizonMs:COURIER_POLICY_V1.journalHorizonMilliseconds}),facts:typescriptFactsV1,committed:rememberedV1(git.committed,files=>files.map(file=>`${file.path}\0${createHash("sha1").update(file.bytes).digest("hex")}`).join()),names:rememberedV1(git.naming,paths=>paths.join()),mesh:(paths,signal,skip)=>courierMeshV1(root,origin,paths,signal,skip),take:()=>courierTakesV1(root),standing:(machines,nowMs)=>courierStandingV1(store,machines,nowMs),publish:rows=>replaceOriginFileV1(store,origin,COURIER_POLICY_V1.verdictsName,JSON.stringify({version:1,rows}))};
}

export function courierMachineV1(root:string):Readonly<{origin:string;store:string}>|undefined{
 try{const found=JSON.parse(readFileSync(join(root,".cache","f","machine.json"),"utf8")) as {originId?:string;storeRoot?:string};return found.originId&&found.storeRoot?{origin:found.originId,store:found.storeRoot}:undefined;}catch{return undefined;}
}

/** 💓️ The sign of life of a part, written after each pass, so that a quiet courier and a dead one can be told apart. */
export type CourierBeatV1=Readonly<{version:1;part:"hub"|"worker";pid:number;startedMs:number;atMs:number;passes:number;passMs:number;error:string|null}>;

/** 🔁️ Runs `turn` every `milliseconds` until the signal aborts: the sign of life after each pass, one line after the first, a lasting fault said once. */
export async function courierLoopV1(root:string,origin:string,part:CourierBeatV1["part"],signal:AbortSignal,say:CourierSayV1,milliseconds:number,turn:()=>Promise<unknown>):Promise<void>{
 const file=join(root,"🗑️generated","courier",`${origin}.beat.json`),startedMs=Date.now();
 let passes=0,failed:string|null=null;
 while(!signal.aborted){
  const from=Date.now(),before:string|null=failed;
  try{await turn();failed=null;}catch(error){if(signal.aborted)break;failed=String((error as Error).message).slice(0,300);if(failed!==before)say(courierTextV1("failed",{reason:failed}));}
  if(signal.aborted&&passes>0)break;
  const beat:CourierBeatV1={version:1,part,pid:process.pid,startedMs,atMs:Date.now(),passes:++passes,passMs:Date.now()-from,error:failed};
  try{mkdirSync(dirname(file),{recursive:true});writeFileSync(`${file}.tmp`,JSON.stringify(beat));renameSync(`${file}.tmp`,file);}catch{}
  if(passes===1)say(courierTextV1("firstPass",{milliseconds:beat.passMs}));
  if(signal.aborted)break;
  await new Promise<void>(done=>{const end=():void=>{clearTimeout(timer);done();},timer=setTimeout(()=>{signal.removeEventListener("abort",end);done();},milliseconds);signal.addEventListener("abort",end,{once:true});});
 }
}

/** ♾️ Runs the part of this machine until the signal aborts, nothing at all while the switch is `off` (read once, here): the hub (an origin that ends in `-server`) judges and creates, every other machine announces. */
export async function runCourierV1(root:string,signal:AbortSignal,say:CourierSayV1):Promise<void>{
 const machine=courierMachineV1(root);
 if(machine===undefined)return;
 const{origin,store}=machine;
 if(courierModeV1(root)==="off")return;
 if(origin.endsWith("-server")){
  const logFile=join(root,"🗑️generated","courier",`${origin}.jsonl`),state=courierHubStateV1();
  const log=(row:CourierJudgedV1):void=>{mkdirSync(dirname(logFile),{recursive:true});appendFileSync(logFile,`${JSON.stringify({version:1,atMs:Date.now(),...row})}\n`);};
  const hub=courierHubPortsV1(root,store,origin,say,log);
  await courierLoopV1(root,origin,"hub",signal,say,COURIER_POLICY_V1.hubTickMilliseconds,()=>courierHubTurnV1(hub,state,Date.now(),undefined,signal));
  return;
 }
 const git=courierGitV1(root),state=courierStateV1(root),changed=new Set<string>();
 const worker:CourierWorkerV1={root,store,origin,say,takes:()=>courierTakesV1(root),facts:typescriptFactsV1,journal:journalIndexV1(store,{horizonMs:COURIER_POLICY_V1.journalHorizonMilliseconds}),untracked:paths=>git.untracked(paths,signal)};
 const watcher=process.platform==="linux"?undefined:watch(root,{recursive:true},(_,name)=>{const path=String(name??"").replaceAll("\\","/");if(path!==""&&!path.startsWith(".git/")&&!path.startsWith(".cache/"))changed.add(path);});
 let scanned=0;
 try{
  await courierLoopV1(root,origin,"worker",signal,say,COURIER_POLICY_V1.workerTickMilliseconds,async()=>{
   if(scanned===0||watcher===undefined&&Date.now()-scanned>=COURIER_POLICY_V1.rescanMilliseconds){for(const path of await git.scan(signal))changed.add(path);scanned=Date.now();}
   const batch=[...changed];changed.clear();
   await courierWorkerTurnV1(worker,state,batch,Date.now(),signal);
  });
 }finally{watcher?.close();}
}
