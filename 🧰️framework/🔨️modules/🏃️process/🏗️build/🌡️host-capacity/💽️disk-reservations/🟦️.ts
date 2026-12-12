import {mkdirSync,readdirSync,readFileSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {randomBytes} from "node:crypto";
import policyDocument from "./🔣️.json" with {type:"json"};

/** 📐️ The authored policy of the disk reservations. @see ./🧬️schema/🔣️.json */
export type DiskReservationPolicyV1=Readonly<{version:1;directory:string;historyFile:string;historyKeep:number;projectionPercent:number;maximumImageSharePercent:number;maximumAgeMilliseconds:number;historyKeys:number;observeMilliseconds:number;pressedObserveMilliseconds:number;backfillAgingMilliseconds:number}>;
export const DISK_RESERVATION_POLICY_V1:DiskReservationPolicyV1=policyDocument as DiskReservationPolicyV1;
/** 🎟️ One heavy command in the ledger: who it is, when it queued, the image it grows, the bytes it is projected to add and the bytes that image used when it queued (`workspace` names the checkout whose compiler lanes it is about to enter, `key` the identity of its target, `startedMs` when it began to run and `observedBytes` what it measurably added so far). */
export type DiskReservationRowV1=Readonly<{id:string;pid:number;atMs:number;operation:string;image:string;workspace?:string;key?:string;projectedBytes:number;usedAtAdmissionBytes:number;startedMs?:number;observedBytes?:number}>;
/** 🧮️ What the commands queued before one command still take from its image, and how many they are. */
export type DiskAheadV1=Readonly<{aheadBytes:number;rows:number}>;
/** 🪂️ What a command that may run ahead of larger queued commands needs to know: the bytes its image has free now, the hard mark of the image and the clock. */
export type DiskBackfillV1=Readonly<{freeBytes:number;hardBytes:number;nowMs:number}>;

/** 📈️ The bytes a command is projected to add to its image: marginal growth, never the usage of the image. The median growth learned for its own target key, else the median of its closest learned sibling (same workspace, operation, subcommand, profile and `-p` package with any target), else the package-size estimate `expectedBytes`; the learned median is raised by the projection percent, and the answer never exceeds the share of the image one command may take (so a lone command is never made to wait for more than the image can ever hold). A command class never lends its history to a target. Pure and language-agnostic.
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export function diskProjectionBytesV1(input:Readonly<{expectedBytes:number;keyHistoryBytes?:readonly number[];siblingHistoryBytes?:readonly number[];imageCapacityBytes?:number}>,policy:DiskReservationPolicyV1=DISK_RESERVATION_POLICY_V1):number{
 const history=[input.keyHistoryBytes,input.siblingHistoryBytes].find(rows=>rows!==undefined&&rows.length>0),sorted=[...history??[]].sort((a,b)=>a-b),median=sorted[Math.floor(sorted.length/2)],ceiling=input.imageCapacityBytes===undefined?Infinity:Math.floor(input.imageCapacityBytes*policy.maximumImageSharePercent/100);
 return Math.min(median===undefined?input.expectedBytes:Math.ceil(median*policy.projectionPercent/100),ceiling);
}

/** 🧶️ The key of the closest sibling of a target key: the same operation, workspace, subcommand, profile and `-p` packages with any other selection (targets, features, flags); `undefined` when the key names no package. Pure and language-agnostic.
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export function diskPackageKeyV1(key:string):string|undefined{
 const parts=key.split("|");
 if(parts.length<6)return undefined;
 const packages=parts[4]!.split(",").filter(name=>name.startsWith("-p=")||name.startsWith("--package="));
 return packages.length===0?undefined:[...parts.slice(0,4),packages.join(","),""].join("|");
}

/** 🎯️ The identity of what a command builds: its operation, its checkout, its subcommand, its profile and the packages, targets, features and flags that select its work (never test filters after `--`, output or color options), so the growth history is learned for the same build again and not for every cargo command alike. Pure and language-agnostic.
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export function diskTargetKeyV1(input:Readonly<{operation:string;args:readonly string[];targets?:readonly string[];workspace?:string}>):string{
 const values=new Set(["-p","--package","--exclude","--bin","--test","--example","--bench","--features","-F","--target","--manifest-path","--projects","--targets"]),ignored=new Set(["--color","--config","-Z","--message-format","--jobs","-j","--target-dir","--lockfile-path"]),flags=new Set(["--workspace","--all","--lib","--bins","--tests","--examples","--benches","--all-targets","--all-features","--no-default-features","--no-run","--doc"]);
 const boundary=input.args.indexOf("--"),tokens=input.operation==="cargo"&&input.args[0]==="cargo"&&boundary>=0?input.args.slice(boundary+1):input.args.slice(input.args[0]===input.operation?1:0),selection:string[]=[];
 let subcommand="",profile="dev";
 for(let at=0;at<tokens.length;at++){
  const token=tokens[at]!;
  if(token==="--")break;
  const[name,inline]=token.startsWith("--")&&token.includes("=")?[token.slice(0,token.indexOf("=")),token.slice(token.indexOf("=")+1)]:[token,undefined];
  if(name==="--release"||name==="-r")profile="release";
  else if(name==="--profile"){profile=inline??tokens[++at]??profile;}
  else if(values.has(name))selection.push(`${name}=${inline??tokens[++at]??""}`);
  else if(flags.has(name))selection.push(name);
  else if(ignored.has(name)){if(inline===undefined)at++;}
  else if(!token.startsWith("-")&&!token.startsWith("+")&&subcommand==="")subcommand=token;
 }
 return [input.operation,input.workspace??"",subcommand,"profile="+profile,[...new Set(selection)].sort().join(","),[...new Set(input.targets??[])].sort().join(",")].join("|");
}

/** ➗️ What one running command is credited of the change its image showed since the last look: the change split evenly over the commands that run on the image (at least one), signed, so what a collection frees is taken off again and the credit is net growth, not the sum of every churn. Pure and language-agnostic.
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export const diskShareBytesV1=(deltaBytes:number,runningRows:number):number=>deltaBytes===0?0:Math.sign(deltaBytes)*Math.ceil(Math.abs(deltaBytes)/Math.max(1,runningRows));

/** 🔺️ The projection of a running command once it has measurably added `ownBytes`: unchanged below its projection, raised to the measured growth by the projection percent once it reaches it (never above the image), so the commands behind it see what it really takes. Pure and language-agnostic.
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export function diskGrownProjectionBytesV1(input:Readonly<{projectedBytes:number;ownBytes:number;imageCapacityBytes?:number}>,policy:DiskReservationPolicyV1=DISK_RESERVATION_POLICY_V1):number{
 if(input.ownBytes<input.projectedBytes)return input.projectedBytes;
 return Math.max(input.projectedBytes,Math.min(Math.ceil(input.ownBytes*policy.projectionPercent/100),input.imageCapacityBytes??Infinity));
}

/** ⏩️ What the live commands queued strictly before `self` (earlier time, ties by id) on the same image still take: the sum of their projections less the growth the image showed since the oldest of them queued (all growth is credited to them, so an unrelated writer can only make the answer smaller, never larger). Nothing queued before `self` is zero, so a lone command is judged exactly as without a ledger and two queued commands can never wait for each other. With `backfill` (EASY style) a smaller command runs ahead of a larger one that is still queued, cannot start now (its own wait would not clear) and has waited less than `backfillAgingMilliseconds`, but only when the smaller command then fits beside what is left ahead of it; a larger command that waited that long, and every command that already started, is never passed, so the head of the line never starves. Pure and language-agnostic.
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export function diskAheadV1(input:Readonly<{rows:readonly DiskReservationRowV1[];self:Pick<DiskReservationRowV1,"id"|"atMs"|"image">&Partial<Pick<DiskReservationRowV1,"projectedBytes">>;usedNowBytes:number|undefined;alive:(row:DiskReservationRowV1)=>boolean;backfill?:DiskBackfillV1}>,policy:DiskReservationPolicyV1=DISK_RESERVATION_POLICY_V1):DiskAheadV1{
 const ahead=input.rows.filter(row=>row.image===input.self.image&&row.id!==input.self.id&&(row.atMs<input.self.atMs||row.atMs===input.self.atMs&&row.id<input.self.id)&&input.alive(row)).sort((a,b)=>a.atMs-b.atMs||(a.id<b.id?-1:1));
 if(ahead.length===0)return Object.freeze({aheadBytes:0,rows:0});
 const take=(rows:readonly DiskReservationRowV1[]):number=>rows.length===0?0:Math.max(0,rows.reduce((sum,row)=>sum+row.projectedBytes,0)-(input.usedNowBytes===undefined?0:Math.max(0,input.usedNowBytes-Math.min(...rows.map(row=>row.usedAtAdmissionBytes)))));
 const whole=Object.freeze({aheadBytes:take(ahead),rows:ahead.length}),need=input.self.projectedBytes,mark=input.backfill;
 if(mark===undefined||need===undefined)return whole;
 const kept=ahead.filter((row,at)=>!(row.startedMs===undefined&&row.projectedBytes>need&&mark.nowMs-row.atMs<policy.backfillAgingMilliseconds&&mark.freeBytes-take(ahead.slice(0,at))<mark.hardBytes+row.projectedBytes));
 if(kept.length===ahead.length)return whole;
 const left=take(kept);
 return mark.freeBytes-left>=mark.hardBytes+need?Object.freeze({aheadBytes:left,rows:kept.length}):whole;
}

const directoryOf=(capacityDirectory:string,policy:DiskReservationPolicyV1)=>join(capacityDirectory,policy.directory);
const alivePid=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch(error){return (error as NodeJS.ErrnoException).code==="EPERM";}};

/** 📒️ The rows of the ledger that are valid, whose process lives and that are younger than the maximum age; a row of a dead process is removed on the way. */
export function liveDiskReservationsV1(capacityDirectory:string,nowMs:number,policy:DiskReservationPolicyV1=DISK_RESERVATION_POLICY_V1,alive:(pid:number)=>boolean=alivePid):readonly DiskReservationRowV1[]{
 const directory=directoryOf(capacityDirectory,policy),rows:DiskReservationRowV1[]=[];
 let names:string[];try{names=readdirSync(directory);}catch{return [];}
 for(const name of names){
  if(!name.endsWith(".json"))continue;
  try{
   const row=JSON.parse(readFileSync(join(directory,name),"utf8")) as DiskReservationRowV1;
   if(typeof row.id!=="string"||!Number.isSafeInteger(row.pid)||!Number.isSafeInteger(row.atMs)||typeof row.image!=="string"||!Number.isSafeInteger(row.projectedBytes)||!Number.isSafeInteger(row.usedAtAdmissionBytes))continue;
   if(nowMs-row.atMs>policy.maximumAgeMilliseconds||!alive(row.pid)){rmSync(join(directory,name),{force:true});continue;}
   rows.push(row);
  }catch{}
 }
 return rows;
}

/** 🏠️ The checkouts whose compiler lanes a queued command is about to enter: a collector must not take the completed units of such a lane while its command waits for room. */
export const queuedDiskWorkspacesV1=(capacityDirectory:string,nowMs:number,policy:DiskReservationPolicyV1=DISK_RESERVATION_POLICY_V1):ReadonlySet<string>=>new Set(liveDiskReservationsV1(capacityDirectory,nowMs,policy).flatMap(row=>row.workspace===undefined?[]:[row.workspace]));

/** 📖️ The net peak growths recorded for a target key, oldest first. They live in `historyFile`, whose name carries the sample semantics: the file of the earlier gross samples (summed rises, class keys) is never read, so those samples can no longer inflate a projection. */
export function readDiskGrowthHistoryV1(capacityDirectory:string,name:string,policy:DiskReservationPolicyV1=DISK_RESERVATION_POLICY_V1):readonly number[]{
 try{const rows=(JSON.parse(readFileSync(join(directoryOf(capacityDirectory,policy),policy.historyFile),"utf8")) as Record<string,unknown>)[name];return Array.isArray(rows)?rows.filter(value=>Number.isSafeInteger(value)&&value>0):[];}catch{return [];}
}
/** 🧭️ The projection of a command that is not queued yet: its own history, its closest sibling's, else `expectedBytes`, see `diskProjectionBytesV1`. */
export function projectedDiskBytesV1(capacityDirectory:string,input:Readonly<{key?:string;expectedBytes:number;imageCapacityBytes?:number}>,policy:DiskReservationPolicyV1=DISK_RESERVATION_POLICY_V1):number{
 const sibling=input.key===undefined?undefined:diskPackageKeyV1(input.key);
 return diskProjectionBytesV1({expectedBytes:input.expectedBytes,...input.key===undefined?{}:{keyHistoryBytes:readDiskGrowthHistoryV1(capacityDirectory,input.key,policy)},...sibling===undefined?{}:{siblingHistoryBytes:readDiskGrowthHistoryV1(capacityDirectory,sibling,policy)},...input.imageCapacityBytes===undefined?{}:{imageCapacityBytes:input.imageCapacityBytes}},policy);
}
function recordDiskGrowthV1(capacityDirectory:string,names:readonly string[],bytes:number,policy:DiskReservationPolicyV1):void{
 if(!Number.isSafeInteger(bytes)||bytes<=0)return;
 try{
  const directory=directoryOf(capacityDirectory,policy),file=join(directory,policy.historyFile);let all:Record<string,unknown>={};
  try{all=JSON.parse(readFileSync(file,"utf8"));}catch{}
  for(const name of names){const rows=readDiskGrowthHistoryV1(capacityDirectory,name,policy);delete all[name];all[name]=[...rows,bytes].slice(-policy.historyKeep);}
  for(const name of Object.keys(all).slice(0,Math.max(0,Object.keys(all).length-policy.historyKeys)))delete all[name];
  mkdirSync(directory,{recursive:true});
  const temporary=`${file}.${process.pid}.tmp`;writeFileSync(temporary,JSON.stringify(all));renameSync(temporary,file);
 }catch{}
}
function rewriteRowV1(file:string,patch:Partial<DiskReservationRowV1>):DiskReservationRowV1|undefined{
 try{
  const disk=JSON.parse(readFileSync(file,"utf8")) as DiskReservationRowV1;
  const next:DiskReservationRowV1=Object.freeze({...disk,...patch,projectedBytes:Math.max(disk.projectedBytes,patch.projectedBytes??0)});
  writeFileSync(file+"."+process.pid+".tmp",JSON.stringify(next));renameSync(file+"."+process.pid+".tmp",file);return next;
 }catch{return undefined;}
}

/** 🔼️ Raises the projection of a live row of another process (the enclosing command of a nested one, which learns what its nested work predicts); false when the row is gone. */
export function raiseDiskReservationV1(capacityDirectory:string,id:string,projectedBytes:number,policy:DiskReservationPolicyV1=DISK_RESERVATION_POLICY_V1):boolean{
 const file=join(directoryOf(capacityDirectory,policy),id+".json");
 try{const row=JSON.parse(readFileSync(file,"utf8")) as DiskReservationRowV1;if(projectedBytes>row.projectedBytes)rewriteRowV1(file,{projectedBytes});return true;}catch{return false;}
}

/** 👁️ What one look at a running row found: its own measured growth and its projection (raised when the growth reached it). */
export type DiskObservedV1=Readonly<{ownBytes:number;projectedBytes:number;raised:boolean}>;

/** 🎟️ A registered command: its row, whether it shares the row of an enclosing command, the projected bytes, what is queued before it, its start, its looks at the growing image, its raise and its release. */
export type DiskReservationV1=Readonly<{row:DiskReservationRowV1;nested:boolean;ahead(usedNowBytes:number|undefined,backfill?:DiskBackfillV1):DiskAheadV1;start(usedNowBytes:number|undefined):void;observe(usedNowBytes:number|undefined):DiskObservedV1|undefined;raise(projectedBytes:number):void;release(usedEndBytes:number|undefined,ownBytes?:number):void}>;

/** 🖊️ Registers one heavy command in the ledger before it waits for room: its row is written first and judged afterwards, so of two commands that queue together exactly one is ahead of the other. A live `held` row of an enclosing command is shared instead of opened (`nested`), whatever image the nested command resolves (a re-executed `repo` or a lane born in another shard image is still the work its parent was admitted for): the nested command is judged behind what is queued before that row, may only raise it, and never releases it. Once started, `observe` credits the command its share of the image growth (or what `own` measures when the owner can count its own bytes), raises its row when that reaches the projection, and `release` records the net peak growth under its target key and its closest sibling (clamped to the image share), also for a run that shared the image. A ledger that cannot be written leaves the command unqueued (never fails it).
 * @see ./🧬️schema/🔣️.json */
export function openDiskReservationV1(capacityDirectory:string,input:Readonly<{operation:string;image:string;workspace?:string;key?:string;held?:string;own?:()=>number|undefined;expectedBytes:number;imageCapacityBytes?:number;usedBytes:number;nowMs:number;pid?:number;clock?:()=>number}>,policy:DiskReservationPolicyV1=DISK_RESERVATION_POLICY_V1):DiskReservationV1{
 const clock=input.clock??Date.now,directory=directoryOf(capacityDirectory,policy),heldRow=input.held===undefined?undefined:liveDiskReservationsV1(capacityDirectory,input.nowMs,policy).find(row=>row.id===input.held);
 if(heldRow!==undefined)return Object.freeze({row:heldRow,nested:true,
  ahead:(usedNowBytes,backfill)=>diskAheadV1({rows:liveDiskReservationsV1(capacityDirectory,clock(),policy),self:heldRow,usedNowBytes,alive:()=>true,...backfill===undefined?{}:{backfill}},policy),
  start:()=>undefined,observe:()=>undefined,raise:projectedBytes=>{if(heldRow.image===input.image)raiseDiskReservationV1(capacityDirectory,heldRow.id,projectedBytes,policy);},release:()=>undefined});
 const projectedBytes=projectedDiskBytesV1(capacityDirectory,{expectedBytes:input.expectedBytes,...input.key===undefined?{}:{key:input.key},...input.imageCapacityBytes===undefined?{}:{imageCapacityBytes:input.imageCapacityBytes}},policy);
 let current:DiskReservationRowV1=Object.freeze({id:randomBytes(6).toString("hex"),pid:input.pid??process.pid,atMs:input.nowMs,operation:input.operation,image:input.image,...input.workspace===undefined?{}:{workspace:input.workspace},...input.key===undefined?{}:{key:input.key},projectedBytes,usedAtAdmissionBytes:input.usedBytes});
 const file=join(directory,current.id+".json");
 let written=false,shared=false,released=false,started=false,looked=false,lastUsed=input.usedBytes,net=0,peak=0;
 try{mkdirSync(directory,{recursive:true});writeFileSync(file+".tmp",JSON.stringify(current));renameSync(file+".tmp",file);written=true;}catch{}
 const others=(nowMs:number)=>liveDiskReservationsV1(capacityDirectory,nowMs,policy).filter(other=>other.id!==current.id&&other.image===current.image);
 if(written&&others(input.nowMs).length>0)shared=true;
 const update=(patch:Partial<DiskReservationRowV1>)=>{if(!written)return;current=rewriteRowV1(file,patch)??current;};
 return Object.freeze({get row(){return current;},nested:false,
  ahead(usedNowBytes,backfill){
   if(!written)return Object.freeze({aheadBytes:0,rows:0});
   const rows=liveDiskReservationsV1(capacityDirectory,clock(),policy),result=diskAheadV1({rows,self:current,usedNowBytes,alive:()=>true,...backfill===undefined?{}:{backfill}},policy);
   if(rows.some(other=>other.id!==current.id&&other.image===current.image))shared=true;
   return result;
  },
  start(usedNowBytes){if(started||released)return;started=true;if(usedNowBytes!==undefined)lastUsed=usedNowBytes;update({startedMs:clock()});},
  observe(usedNowBytes){
   if(!written||!started||released||usedNowBytes===undefined)return undefined;
   const running=others(clock()).filter(other=>other.startedMs!==undefined).length+1;
   net+=diskShareBytesV1(usedNowBytes-lastUsed,running);peak=Math.max(peak,net);lastUsed=usedNowBytes;looked=true;
   const ownBytes=input.own?.()??peak,grown=diskGrownProjectionBytesV1({projectedBytes:current.projectedBytes,ownBytes,...input.imageCapacityBytes===undefined?{}:{imageCapacityBytes:input.imageCapacityBytes}},policy),raised=grown>current.projectedBytes;
   if(raised||ownBytes!==(current.observedBytes??0))update({projectedBytes:grown,observedBytes:ownBytes});
   return Object.freeze({ownBytes,projectedBytes:current.projectedBytes,raised});
  },
  raise(bytes){if(bytes>current.projectedBytes)update({projectedBytes:bytes});},
  release(usedEndBytes,ownBytes){
   if(released)return;released=true;
   if(!written)return;
   rmSync(file,{force:true});
   const measured=ownBytes??input.own?.()??(looked?peak:!shared&&others(clock()).length===0&&usedEndBytes!==undefined?usedEndBytes-current.usedAtAdmissionBytes:undefined),sibling=current.key===undefined?undefined:diskPackageKeyV1(current.key),ceiling=input.imageCapacityBytes===undefined||current.operation==="lane"?Infinity:Math.floor(input.imageCapacityBytes*policy.maximumImageSharePercent/100);
   if(measured!==undefined)recordDiskGrowthV1(capacityDirectory,[...new Set([...current.key===undefined?[]:[current.key],...sibling===undefined?[]:[sibling]])],Math.min(measured,ceiling),policy);
  }});
}

/** ⏱️ Looks at a running reservation every `observeMilliseconds` (every `pressedObserveMilliseconds` while the image is `pressed`, below its low watermark, where a link or a burst of compiles can fill it within seconds) so the commands queued behind it see what it really takes; while the image is pressed it also asks `relieve` (collect stale units, relocate idle lanes) once at a time, before the image runs out of space. Returns the stop. The timer never keeps the process alive. */
export function watchDiskReservationV1(reservation:DiskReservationV1,ports:Readonly<{used:()=>number|undefined;pressed?:()=>boolean;relieve?:()=>Promise<unknown>;schedule?:(tick:()=>void,milliseconds:number)=>()=>void}>,policy:DiskReservationPolicyV1=DISK_RESERVATION_POLICY_V1):()=>void{
 let relieving=false,stopped=false,timer:ReturnType<typeof setTimeout>|undefined;
 const tick=()=>{
  try{reservation.observe(ports.used());}catch{}
  let pressed=false;try{pressed=ports.pressed?.()===true;}catch{}
  if(pressed&&ports.relieve!==undefined&&!relieving){relieving=true;void ports.relieve().catch(()=>undefined).finally(()=>{relieving=false;});}
  };
 if(ports.schedule!==undefined)return ports.schedule(()=>{tick();},policy.observeMilliseconds);
 const next=()=>{timer=setTimeout(()=>{tick();if(!stopped)next();},ports.pressed?.()===true?policy.pressedObserveMilliseconds:policy.observeMilliseconds);timer.unref();};
 next();
 return()=>{stopped=true;if(timer!==undefined)clearTimeout(timer);};
}
