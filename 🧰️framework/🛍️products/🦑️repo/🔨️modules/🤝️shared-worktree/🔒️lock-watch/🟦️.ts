/** 🔒️ One round of the lock watch: read the workspaces a change reaches, name each new misfit once and each recovery once, and offer the corrected locks Cargo accepts as one stage. A round in which nothing changed says nothing and saves nothing. Everything the round touches comes through its ports; nothing is written to the checkout.
 * @see ./🧬️schema/🔣️.json */
import {createHash} from "node:crypto";
import {posix} from "node:path";
import {lockAffectedV1,lockChangedV1,lockNoteV1,lockPruneV1,type LockInventoryV1,type LockStatsV1} from "./🧮️inventory/🟦️.ts";

export type LockGapV1=Readonly<{manifest:string;lock:string;line:string}>;
export type LockReadingV1=Readonly<{gaps:readonly LockGapV1[];unread?:string}>;
export type LockReadV1=Readonly<{reading:LockReadingV1;reach:readonly string[]}>;
/** 🔀️ What Cargo made of the lock of one workspace: `base` and `sum` are the sums of the lock as it is and as corrected, `detail` what Cargo said or which outside packages would differ. */
export type LockCorrectionV1=Readonly<{verdict:"accepted"|"refused"|"unjudged"|"outside"|"unchanged";base:string;sum:string;detail?:string}>;
export type LockProblemV1=Readonly<{code:"outside-change";subject:string}>;
export type LockWorkspaceStateV1={lines:string[];said?:string;judged?:{inputs:string;verdict:Exclude<LockCorrectionV1["verdict"],"unjudged">;base:string;sum:string;detail?:string}};
export type LockWatchStateV1={version:1;workspaces:Record<string,LockWorkspaceStateV1>;unread:Record<string,string>;pending:string[];unproposed:string[];asked:Record<string,number>;offline?:boolean;diskLow?:boolean};
export type LockRowV1=Readonly<
 |{kind:"misfit";workspace:string;lines:readonly (readonly [string,string])[];count:number;manifest:string;machine?:string;atMs?:number}
 |{kind:"fits";workspace:string}
 |{kind:"unread"|"unjudged"|"refused";workspace:string;detail:string}
 |{kind:"left-out";workspace:string;problems:readonly LockProblemV1[]}
 |{kind:"no-proposal"|"proposed";workspace:string}
 |{kind:"index"|"offline";names:readonly string[]}
 |{kind:"disk";freeGiB:number;minimumGiB:number}
 |{kind:"stage";action:"written"|"removed";locks:number;directory:string}>;
export type LockStageV1=Readonly<{version:1;id:string;lane:string;title:string;after:readonly string[];deletes:readonly string[];bases:Readonly<Record<string,string>>}>;
export type LockHeldStageV1=Readonly<{bases:Readonly<Record<string,string>>;sums:Readonly<Record<string,string>>}>;
export type LockPolicyV1=Readonly<{version:1;intervalSeconds:number;fullSeconds:number;confirmSeconds:number;quietSeconds:number;minimumFreeGiB:number;cargoSeconds:number;recycleMiB:number;priority:number;linesPerRow:number;stageId:string;indexUrl:string;indexSeconds:number;fetchSeconds:number}>;
export type LockPhaseV1="reading"|"confirming"|"correcting"|"done";
export type LockWatchPortsV1=LockStatsV1&Readonly<{
 folders(known:readonly string[],full:boolean):readonly string[];
 read(folders:readonly string[],phase:"reading"|"confirming"):Promise<ReadonlyMap<string,LockReadV1>>;
 correct(folders:readonly string[]):Promise<ReadonlyMap<string,LockCorrectionV1>>;
 missing(folders:readonly string[]):ReadonlyMap<string,readonly string[]>;
 fetch(name:string):Promise<boolean>;
 brought(paths:ReadonlySet<string>):Promise<ReadonlyMap<string,Readonly<{atMs:number;machine:string}>>>;
 freeBytes():number;
 stage:Readonly<{directory:string;held():LockHeldStageV1|undefined;write(stage:LockStageV1,files:ReadonlyMap<string,string>):void;remove():void}>;
 now():number;
 sleep(milliseconds:number):Promise<void>;
 save(state:LockWatchStateV1,inventory:LockInventoryV1):void;
 log(row:LockRowV1):void;
 signal:AbortSignal;
}>;
export type LockSummaryV1=Readonly<{workspaces:number;read:number;misfits:number;asked:number;offered:number}>;

export const lockWatchStateV1=():LockWatchStateV1=>({version:1,workspaces:{},unread:{},pending:[],unproposed:[],asked:{}});
const keyOf=(gap:LockGapV1):string=>JSON.stringify([gap.manifest,gap.line]);
export const lockPathV1=(folder:string):string=>posix.join(folder,"Cargo.lock");

/** 🔁️ Runs one round over `state` and `inventory`. They are saved after the naming and at the end, so a restart repeats nothing that was said; an abort rejects before anything more is written. Answers `undefined` when there was nothing to read. */
export async function lockWatchRoundV1(ports:LockWatchPortsV1,state:LockWatchStateV1,inventory:LockInventoryV1,policy:LockPolicyV1):Promise<LockSummaryV1|undefined>{
 const check=():void=>ports.signal.throwIfAborted();
 const began=ports.now();
 const times=new Map<string,number>();
 const written=(path:string):number=>{if(!times.has(path))times.set(path,ports.stat(path)?.mtimeMs??0);return times.get(path)!;};
 const young=(paths:readonly string[]):boolean=>paths.some(path=>!path.endsWith("/")&&ports.now()-written(path)<policy.quietSeconds*1000);
 const say=(entry:LockWorkspaceStateV1,key:string,row:LockRowV1):void=>{if(entry.said!==key){entry.said=key;ports.log(row);}};
 check();
 const short=():boolean=>{
  const free=ports.freeBytes()/2**30;
  if(free>=policy.minimumFreeGiB)return false;
  if(!state.diskLow){state.diskLow=true;ports.log({kind:"disk",freeGiB:Math.floor(free*10)/10,minimumGiB:policy.minimumFreeGiB});ports.save(state,inventory);}
  return true;
 };
 if(short())return undefined;
 const recovered=state.diskLow===true;
 delete state.diskLow;
 const full=began-inventory.fullMs>=policy.fullSeconds*1000,folders=ports.folders(Object.keys(inventory.reach),full),known=new Set(folders);
 const gone=Object.keys(inventory.reach).filter(folder=>!known.has(folder));
 const changed=full?new Set<string>():lockChangedV1(inventory,ports);
 const settled=(folder:string):boolean=>known.has(folder)&&!young(inventory.reach[folder]??[]);
 const affected=full?folders:[...new Set([...lockAffectedV1(inventory,folders,changed),...state.pending.filter(settled)])].sort();
 if(!affected.length&&!gone.length&&!state.unproposed.some(settled)){if(recovered)ports.save(state,inventory);return undefined;}
 times.clear();
 for(const folder of Object.keys(state.workspaces))if(!known.has(folder))delete state.workspaces[folder];
 const answered=await ports.read(affected,"reading"),noted=new Set<string>(),waiting=new Set<string>();
 check();
 for(const[folder,{reach}]of answered)lockNoteV1(inventory,folder,reach,ports,began,noted);
 const first=new Map(affected.map(folder=>[folder,answered.get(folder)??{reading:{gaps:[],unread:"no-answer"},reach:[]}]));
 const doubtful=affected.filter(folder=>{
  const reading=first.get(folder)!.reading,held=state.workspaces[folder];
  return reading.gaps.some(gap=>!held?.lines.includes(keyOf(gap)))||held!==undefined&&!reading.gaps.length&&reading.unread===undefined;
 });
 if(doubtful.length){await ports.sleep(policy.confirmSeconds*1000);check();}
 const second=doubtful.length?await ports.read(doubtful,"confirming"):new Map<string,LockReadV1>();
 check();
 const fresh:{folder:string;gaps:LockGapV1[]}[]=[];
 for(const folder of affected){
  const one=first.get(folder)!.reading,two=second.get(folder)?.reading,held=state.workspaces[folder];
  if(one.unread===undefined)delete state.unread[folder];
  else{waiting.add(folder);if(state.unread[folder]!==one.unread){state.unread[folder]=one.unread;ports.log({kind:"unread",workspace:folder,detail:one.unread});}}
  if(!two){
   if(doubtful.includes(folder))waiting.add(folder);
   continue;
  }
  if(held&&!one.gaps.length&&!two.gaps.length&&one.unread===undefined&&two.unread===undefined){delete state.workspaces[folder];ports.log({kind:"fits",workspace:folder});continue;}
  const agreed=two.gaps.filter(gap=>one.gaps.some(other=>keyOf(other)===keyOf(gap))&&!held?.lines.includes(keyOf(gap)));
  if(agreed.length&&!young(agreed.flatMap(gap=>[gap.manifest,gap.lock])))fresh.push({folder,gaps:agreed});
  else if(agreed.length||two.gaps.length!==one.gaps.length||!one.gaps.length)waiting.add(folder);
 }
 if(fresh.length){
  const journal=await ports.brought(new Set(fresh.flatMap(({gaps})=>gaps.flatMap(gap=>[gap.manifest,gap.lock]))));
  check();
  for(const{folder,gaps}of fresh){
   const gap=gaps[0]!,latest=[gap.manifest,gap.lock].flatMap(path=>journal.has(path)?[journal.get(path)!]:[]).sort((a,b)=>b.atMs-a.atMs)[0];
   const entry=state.workspaces[folder]??={lines:[]};
   entry.lines=[...new Set([...entry.lines,...gaps.map(keyOf)])];
   delete entry.said;
   ports.log({kind:"misfit",workspace:folder,manifest:gap.manifest,count:gaps.length,lines:gaps.slice(0,policy.linesPerRow).map(row=>[row.manifest,row.line] as const),...latest?{machine:latest.machine,atMs:latest.atMs}:{}});
  }
 }
 const reread=new Set(affected),stale=affected.filter(folder=>state.workspaces[folder]);
 if(full)inventory.fullMs=began;
 state.pending=[...new Set([...state.pending.filter(folder=>known.has(folder)&&!reread.has(folder)),...waiting])].sort();
 state.unproposed=[...new Set([...state.unproposed,...stale])].filter(folder=>known.has(folder)&&state.workspaces[folder]).sort();
 ports.save(state,inventory);
 times.clear();
 const inputsOf=(folder:string):string=>createHash("sha256").update(JSON.stringify([ports.sum(lockPathV1(folder)),(inventory.reach[folder]??[]).map(path=>ports.sum(path)??null)])).digest("hex");
 const later=new Set(state.unproposed),wanted=new Map<string,string>();
 let asked=0;
 for(const folder of state.unproposed.filter(settled)){
  const inputs=inputsOf(folder);
  if(state.workspaces[folder]!.judged?.inputs===inputs)later.delete(folder);
  else wanted.set(folder,inputs);
 }
 if(wanted.size){
  if(short())return undefined;
  const found=new Map(await ports.correct([...wanted.keys()]));
  check();
  const missing=ports.missing([...found].filter(([,correction])=>correction.verdict==="unjudged").map(([folder])=>folder)),now=ports.now();
  for(const[name,at]of Object.entries(state.asked))if(now-at>=policy.indexSeconds*1000)delete state.asked[name];
  const names=[...new Set([...missing.values()].flat())].filter(name=>!(name in state.asked)).sort();
  if(names.length){
   for(const name of names)state.asked[name]=now;
   ports.save(state,inventory);
   ports.log({kind:"index",names});
   const got=new Set<string>();
   for(const name of names){
    check();
    if(await ports.fetch(name))got.add(name);
   }
   if(got.size){
    delete state.offline;
    const again=[...missing].filter(([,list])=>list.some(name=>got.has(name))).map(([folder])=>folder);
    for(const[folder,correction]of await ports.correct(again))found.set(folder,correction);
    check();
   }else if(!state.offline){state.offline=true;ports.log({kind:"offline",names});}
  }
  for(const[folder,inputs]of wanted){
   const correction=found.get(folder),entry=state.workspaces[folder]!;
   if(!correction||inputsOf(folder)!==inputs)continue;
   later.delete(folder);
   asked++;
   const{verdict,base,sum,detail=""}=correction,key=verdict==="accepted"?verdict+" "+inputs:verdict==="outside"?verdict+" "+detail:verdict;
   if(verdict!=="unjudged")entry.judged={inputs,verdict,base,sum,...detail?{detail}:{}};
   if(verdict==="accepted")say(entry,key,{kind:"proposed",workspace:folder});
   else if(verdict==="outside")say(entry,key,{kind:"left-out",workspace:folder,problems:[{code:"outside-change",subject:detail}]});
   else if(verdict==="unchanged")say(entry,key,{kind:"no-proposal",workspace:folder});
   else say(entry,key,{kind:verdict,workspace:folder,detail});
  }
 }
 const offered=Object.keys(state.workspaces).sort().filter(folder=>{const judged=state.workspaces[folder]!.judged;return judged?.verdict==="accepted"&&!later.has(folder)&&ports.sum(lockPathV1(folder))===judged.base;});
 const bases=Object.fromEntries(offered.map(folder=>[lockPathV1(folder),state.workspaces[folder]!.judged!.base])),files=new Map(offered.map(folder=>[lockPathV1(folder),state.workspaces[folder]!.judged!.sum]));
 if(short())return undefined;
 const held=ports.stage.held();
 const same=held!==undefined&&Object.keys(held.bases).length===offered.length&&[...files].every(([path,sum])=>held.bases[path]===bases[path]&&held.sums[path]===sum);
 if(offered.length&&!same){
  ports.stage.write({version:1,id:policy.stageId,lane:"agent",title:`lock-watch: ${offered.length} Cargo.lock files follow their manifests, each completed and accepted by cargo metadata --offline`,after:[],deletes:[],bases},files);
  ports.log({kind:"stage",action:"written",locks:offered.length,directory:ports.stage.directory});
 }else if(held!==undefined&&!offered.length){
  ports.stage.remove();
  ports.log({kind:"stage",action:"removed",locks:Object.keys(held.bases).length,directory:ports.stage.directory});
 }
 state.unproposed=[...later].sort();
 lockPruneV1(inventory,folders);
 ports.save(state,inventory);
 return {workspaces:folders.length,read:reread.size,misfits:Object.keys(state.workspaces).length,asked,offered:offered.length};
}
