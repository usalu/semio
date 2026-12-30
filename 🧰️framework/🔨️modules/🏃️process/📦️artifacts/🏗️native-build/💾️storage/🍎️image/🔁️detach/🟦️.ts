import{requireNativeStorageRootCapabilityV1}from"../../🛂️root-capability/🟦️.ts";
import{processIdentityOfV1}from"../../../../../🔖️identity/🟦️.ts";
import{nativeImageHdiutilProgramV1}from"../🛠️hdiutil/🟦️.ts";
import{detachDiskImageAsyncV1,detachUnmountedDiskImageAsyncV1,imageRunOfThrowingV1,listDiskImagesAsyncV1,realPathV1,requireImageDetachedV1}from"../../../../../💿️image-detach/🟦️.ts";
import{parseNativeImageMountTableV1,readNativeImageMountTableV1}from"../🧩️shard/🔎️inventory/🟦️.ts";
import{execFile}from"node:child_process";
import{nativeImageSystemCensusV1,type NativeImageFileCensusV1}from"./🔬️census/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};
const policy=schema.definitions.Policy.const,texts=schema.definitions.Texts.const;
/** 📐️ The schema-declared bounds of the busy-detach retry: attempts, back-off steps and the holder census.
 * @see ./🧬️schema/🔣️.json */
export const NATIVE_IMAGE_DETACH_POLICY_V1=policy;
/** 🎯️ The exit statuses a command run declares as normal answers (the schema's `holderAcceptedStatuses`: `lsof` exits 1 for no holder): the runner returns the output of such a run as a result, it neither throws nor counts as a failure. */
export type NativeImageExpectedExitV1=Readonly<{acceptedStatuses:readonly number[];holderCensus?:true}>;
/** 🏃️ One command run to completion that answers its output; `signal` cancels it, `expected` declares its normal exit statuses. */
export type NativeImageCommandRunnerV1=(program:string,args:readonly string[],signal?:AbortSignal,expected?:NativeImageExpectedExitV1)=>Promise<string>;
const holdersExpected:NativeImageExpectedExitV1=Object.freeze({acceptedStatuses:policy.holderAcceptedStatuses,holderCensus:true}),backingExpected:NativeImageExpectedExitV1=Object.freeze({acceptedStatuses:policy.backingHolderAcceptedStatuses,holderCensus:true});
/** 🔖️ One process that keeps files open on a mounted image: the shared process identity (pid and creation time, 0 when unknown) and its command name. */
export type NativeImageHolderV1=Readonly<{pid:number;startMs:number;command:string}>;
/** 🔌️ The effects of one polite detach: the detach itself (never forced), the mounts nested strictly inside a mount (deepest first), the holder census and a cancellable wait. */
export type NativeImageDetachPortV1=Readonly<{detach(mountPoint:string):Promise<void>;nested(mountPoint:string):Promise<readonly string[]>;holders(mountPoint:string):Promise<readonly NativeImageHolderV1[]>;sleep(milliseconds:number):Promise<void>}>;
/** 🧾️ Tells whether a failed detach only reports that something still uses the image (`hdiutil` status 16 `Resource busy`, `umount` status 32 `target is busy`, a Windows VHD held by another process): the one failure a retry can cure. Pure and language-agnostic. */
export function nativeImageDetachBusyV1(error:unknown):boolean{const text=error instanceof Error?error.message:String(error);return policy.busyStatuses.some(status=>text.includes(" exited with status "+status+" signal null"))||policy.busyTexts.some(marker=>text.includes(marker));}
/** 📋️ Reads the holders from `lsof -F pc` output (`p<pid>` starts a process, `c<command>` names it), each pid once, ascending. Pure and language-agnostic. See https://man7.org/linux/man-pages/man8/lsof.8.html */
export function parseNativeImageHoldersV1(text:string):readonly Readonly<{pid:number;command:string}>[]{
 const rows=new Map<number,string>();let pid=0;
 for(const line of text.split("\n")){
  if(line.startsWith("p")){const value=Number(line.slice(1));pid=Number.isSafeInteger(value)&&value>0?value:0;if(pid>0&&!rows.has(pid))rows.set(pid,"");}
  else if(line.startsWith("c")&&pid>0&&rows.get(pid)==="")rows.set(pid,line.slice(1));
 }
 return Object.freeze([...rows].sort((left,right)=>left[0]-right[0]).map(([id,command])=>Object.freeze({pid:id,command})));
}
/** 📊️ The seconds to wait before the next attempt: the declared steps, the last one repeated. */
export function nativeImageDetachBackoffMillisecondsV1(attempt:number):number{const steps=policy.backoffMilliseconds;return steps[Math.min(Math.max(0,attempt),steps.length-1)]!;}
const fill=(template:string,values:Readonly<Record<string,string>>)=>template.replace(/<([A-Za-z]+)>/gu,(whole,name)=>values[name]??whole);
const both=(row:Readonly<{en:string;de:string}>,values:Readonly<Record<string,string>>|((language:"en"|"de")=>Readonly<Record<string,string>>))=>(["en","de"] as const).map(language=>fill(row[language],typeof values==="function"?values(language):values)).join(" / ");
const describe=(holders:readonly NativeImageHolderV1[],nested:readonly string[]=[],language:"en"|"de"="en")=>holders.length+nested.length?[...nested.map(point=>fill(texts.nested[language],{mountPoint:point})),...holders.slice(0,policy.maximumReportedHolders).map(row=>row.command+" pid "+row.pid+(row.startMs>0?" start "+new Date(row.startMs).toISOString():""))].join(", ")+(holders.length>policy.maximumReportedHolders?", +"+(holders.length-policy.maximumReportedHolders):""):both(texts.none,{});
/** 🔁️ Detaches an image politely and waits out a transient reader: a busy refusal (status 16) is retried with the declared back-off, every wait is reported in English and German with the holders named by pid and start time, cancellation (`check` throws) ends the wait at once, and a still busy image after the last attempt fails with the holders named. It never forces: a live reader keeps its files. Any other failure propagates unchanged. `ready` observes between attempts that the image is already gone (a concurrent detach) and then ends the loop. */
export async function detachNativeImageWithRetryV1(given:Readonly<{port:NativeImageDetachPortV1;mountPoint:string;say:(line:string)=>void;check:()=>void;ready?:()=>boolean}>):Promise<void>{
 requireNativeStorageRootCapabilityV1(given.mountPoint,"detach-image");for(let attempt=0;;attempt++){
  given.check();
  try{for(const inner of await given.port.nested(given.mountPoint).catch(()=>[] as readonly string[]))await given.port.detach(inner);await given.port.detach(given.mountPoint);return;}
  catch(error){
   given.check();
   if(!nativeImageDetachBusyV1(error))throw error;
   if(given.ready?.()===true)return;
   const nested=await given.port.nested(given.mountPoint).catch(()=>[] as readonly string[]),holders=(await Promise.all([given.mountPoint,...nested].map(point=>given.port.holders(point).catch(()=>[] as readonly NativeImageHolderV1[])))).flat().filter((row,index,all)=>all.findIndex(other=>other.pid===row.pid)===index);given.check();
   if(attempt+1>=policy.maximumAttempts){const refusal=new Error(both(texts.exhausted,language=>({mountPoint:given.mountPoint,attempts:String(policy.maximumAttempts),holders:describe(holders,nested,language)})));(refusal as Error&{cause?:unknown}).cause=error;throw refusal;}
   const wait=nativeImageDetachBackoffMillisecondsV1(attempt);
   given.say(both(texts.waiting,language=>({mountPoint:given.mountPoint,attempt:String(attempt+1),attempts:String(policy.maximumAttempts),seconds:String(wait/1000),holders:describe(holders,nested,language)})));
   await given.port.sleep(wait);
  }
 }
}
/** 🍎️ The macOS port: `hdiutil detach <mount>` without force, `/sbin/mount` for the mounts nested inside (a shard image a killed process left attached below its parent), `lsof -F pc +f -- <mount>` for the holders (an empty census is a normal answer, lsof exits 1 then) enriched with the shared process identity, and a wait that a cancellation ends. */
export function createNativeImageDetachPortV1(given:Readonly<{cwd:string;run:NativeImageCommandRunnerV1;sleep:(milliseconds:number)=>Promise<void>;startOf?:(pid:number)=>number;image?:string}>):NativeImageDetachPortV1{
 const startOf=given.startOf??(pid=>processIdentityOfV1(pid)?.startMs??0),known=new Map<string,string>(),ports={run:imageRunOfThrowingV1((program,args)=>given.run(program,args))};
 const imageAt=async(mountPoint:string):Promise<string|undefined>=>{const at=realPathV1(mountPoint);return(await listDiskImagesAsyncV1(ports))?.find(row=>row.mounts.some(mount=>realPathV1(mount)===at))?.image;};
 return Object.freeze({
  detach:async mountPoint=>{
   const image=known.get(mountPoint)??given.image??await imageAt(mountPoint);
   if(image===undefined)throw new Error("The disk image mounted at "+mountPoint+" is not listed; nothing was detached / Das Abbild bei "+mountPoint+" ist nicht aufgelistet; nichts wurde ausgehaengt");
   known.set(mountPoint,image);
   const request={image,mount:mountPoint,force:"never"} as const;requireImageDetachedV1(await detachDiskImageAsyncV1(request,ports),request);
  },
  nested:async mountPoint=>{
   try{
    const inner=Object.freeze(parseNativeImageMountTableV1(await readNativeImageMountTableV1(given.run)).map(row=>row.mountPoint).filter(point=>point.startsWith(mountPoint+"/")).sort((left,right)=>right.split("/").length-left.split("/").length||(left<right?1:-1)));
    if(inner.length>0)for(const point of inner){const image=await imageAt(point);if(image!==undefined)known.set(point,image);}
    return inner;
   }catch{return[];}
  },
  holders:async mountPoint=>{
   let text="";try{text=await given.run(policy.holderProgram,policy.holderArguments.map(part=>fill(part,{mountPoint})),undefined,holdersExpected);}catch{return[];}
   return Object.freeze(parseNativeImageHoldersV1(text).map(row=>Object.freeze({...row,startMs:startOf(row.pid)})));
  },
  sleep:given.sleep
 });
}
/** 🛌️ Waits `milliseconds` and rejects with the cancellation of `check` as soon as it throws (polled every 250 ms), so a cancelled retry never sleeps out its back-off. */
export function nativeImageDetachSleepV1(check:()=>void,pollMilliseconds:number=250):(milliseconds:number)=>Promise<void>{
 return async milliseconds=>{for(let left=milliseconds;left>0;left-=pollMilliseconds){check();await new Promise<void>(resolve=>{const timer=setTimeout(resolve,Math.min(pollMilliseconds,left));timer.unref?.();});}check();};
}
/** 🔭️ Counts the processes other than `ownPid` that keep files open on the image mounted at `mountPoint` (`lsof -F pc +f -- <mount>`; the declared accepted status 1 is lsof's answer for none). It fails closed: any other failure of the census rejects, so a caller that must not touch a used image never takes an unknown census for an empty one. See https://man7.org/linux/man-pages/man8/lsof.8.html */
export async function nativeImageHolderCountV1(run:NativeImageCommandRunnerV1,mountPoint:string,ownPid:number=process.pid):Promise<number>{
 const text=await run(policy.holderProgram,policy.holderArguments.map(part=>fill(part,{mountPoint})),undefined,holdersExpected);
 return parseNativeImageHoldersV1(text).filter(row=>row.pid!==ownPid).length;
}

/** 🧾️ Words the failure of a finished command the one way every image rule reads it (`<command> exited with status <status> signal <signal>`, then the tail of its error output): a normal exit names its status and `signal null`, a killed command `status null` and its signal. Another failure (the command could not start) keeps its own message. Pure and language-agnostic. */
export function nativeImageExitMessageV1(program:string,args:readonly string[],failure:Readonly<{code?:unknown;signal?:unknown;message:string;stderr?:string}>):string{
 const command=[program,...args].join(" "),signal=typeof failure.signal==="string"&&failure.signal!==""?failure.signal:null;
 if(typeof failure.code!=="number"&&signal===null)return command+": "+(failure.stderr||failure.message);
 const head=fill(policy.exitedTemplate,{command,status:typeof failure.code==="number"?String(failure.code):"null",signal:signal??"null"}),tail=(failure.stderr??"").trim().slice(-policy.maximumDiagnosticCharacters);
 return tail===""?head:head+"\n"+tail;
}
/** 🧹️ The error output of a census without the warnings that cannot concern the asked paths: `lsof` names every mount it cannot `stat` (a network volume that stopped answering), and such a warning says nothing about a path that lies on another file system. A warning about the mount that holds an asked path, and every other line, stays. The test is lexical, so it never touches the mount. */
export function nativeImageCensusDiagnosticsV1(stderr:string,paths:readonly string[]):string {
 const head=new RegExp(policy.foreignMountWarning.head,"u"),continuation=policy.foreignMountWarning.continuation.map(pattern=>new RegExp(pattern,"u")),lines=stderr.split("\n"),kept:string[]=[];
 const within=(path:string,mount:string):boolean=>path===mount||path.startsWith(mount.endsWith("/")?mount:mount+"/");
 for(let index=0;index<lines.length;index++){
  const mount=head.exec(lines[index]!)?.[1];
  if(mount===undefined){kept.push(lines[index]!);continue;}
  const block=[lines[index]!];
  while(index+1<lines.length&&continuation.some(pattern=>pattern.test(lines[index+1]!)))block.push(lines[++index]!);
  if(paths.length===0||paths.some(path=>within(path,mount)))kept.push(...block);
 }
 return kept.join("\n").trim();
}

/** 🔬️ Accepts only complete holder records or an empty status-one census from the exact process; the `f` file-set lines of newer `lsof` (one per open file, emitted although only `p` and `c` were asked for) are ignored, they carry no record. */
export function requireNativeImageCensusV1(program:string,args:readonly string[],result:Readonly<{status:number|null;signal:string|null;stdout:string;stderr:string}>,expected:NativeImageExpectedExitV1):string {
 const records=result.stdout.endsWith("\n")?result.stdout.slice(0,-1).split("\n").filter(line=>!/^f/u.test(line)):[];
 const complete=records.length>0&&records.length%2===0&&records.every((line,index)=>{
  if(index%2===1)return /^c[^\r\n]+$/u.test(line);
  const pid=Number(line.slice(1));
  return /^p[1-9][0-9]*$/u.test(line)&&Number.isSafeInteger(pid);
 });
 const asked=args.includes("--")?args.slice(args.indexOf("--")+1):[];
 if(result.signal===null&&result.status!==null&&expected.acceptedStatuses.includes(result.status)&&nativeImageCensusDiagnosticsV1(result.stderr,asked)===""){
  if(result.status===1&&result.stdout===""||result.status===0&&complete)return result.stdout;
 }
 throw Error(nativeImageExitMessageV1(program,args,{code:result.status,signal:result.signal,message:"Incomplete holder census",stderr:result.stderr}));
}

/** 🏃️ Builds the system runner of the image rules: `execFile` bounded by `timeout` and `maxBuffer`, cancellable by `signal`, answering stdout and failing with the message of {@link nativeImageExitMessageV1}, so that a busy detach (status 16) and an empty holder census (status 1) are told apart exactly as on every other runner. */
export function createNativeImageExecRunnerV1(options:Readonly<{timeout?:number;maxBuffer?:number;signal?:AbortSignal}>={}):NativeImageCommandRunnerV1{
 return(program,args,_signal,expected)=>new Promise<string>((done,fail)=>execFile(program,[...args],{encoding:"utf8",...options.maxBuffer===undefined?{}:{maxBuffer:options.maxBuffer},...options.timeout===undefined?{}:{timeout:options.timeout},...options.signal===undefined?{}:{signal:options.signal}},(error,stdout,stderr)=>{
  if(expected?.holderCensus){
   const code=(error as (Error&{code?:unknown})|null)?.code,signal=(error as (Error&{signal?:unknown})|null)?.signal;
   if(error!==null&&typeof code!=="number"&&typeof signal!=="string"){fail(error);return;}
   try{done(requireNativeImageCensusV1(program,args,{status:error===null?0:typeof code==="number"?code:null,signal:typeof signal==="string"?signal:null,stdout,stderr},expected));}catch(refusal){fail(refusal);}
   return;
  }
  if(error===null){done(stdout);return;}
  const failure=error as Error&{code?:unknown;signal?:unknown};
  if(typeof failure.code==="number"&&expected?.acceptedStatuses.includes(failure.code)===true){done(stdout);return;}
  fail(new Error(nativeImageExitMessageV1(program,args,{code:failure.code,signal:failure.signal,message:failure.message,stderr}),{cause:error}));
 }));
}

/** 🔌️ The effects of the backing wait: whether the backing file is still attached or held, the clock and a sleep. */
export type NativeImageBackingWaitPortV1=Readonly<{held():Promise<boolean>;now():number;sleep(milliseconds:number):Promise<void>;release?():Promise<boolean>;diagnostic?():string|undefined}>;
/** 🕰️ Waits until the backing file of an image has no attachment and no open handle (polled every `backingPollMilliseconds`, bounded by `backingDeadlineMilliseconds` on the injected clock), so a resize never runs against a held backing (`hdiutil` status 35 `EAGAIN`). `check` throws on cancellation and is polled before every probe and sleep. A backing that stays held for `backingStaleMilliseconds` is offered to `release` (once per such window): the stale attachment of an earlier, ended attempt is detached politely, so the wait ends at once instead of running out its deadline. See https://ss64.com/mac/hdiutil.html */
export async function waitNativeImageBackingFreeV1(given:Readonly<{port:NativeImageBackingWaitPortV1;check:()=>void;image?:string}>):Promise<void>{
 const start=given.port.now();let released=0;
 for(;;){
  given.check();
  if(!await given.port.held())return;
  const spent=given.port.now()-start;
  if(given.port.release!==undefined&&spent>=policy.backingStaleMilliseconds*(released+1)){released++;given.check();if(await given.port.release())continue;}
  if(spent>=policy.backingDeadlineMilliseconds){const diagnostic=given.port.diagnostic?.();throw new Error(fill(texts.backingHeld.en,{image:given.image??"",seconds:String(Math.round(spent/1000))})+" / "+fill(texts.backingHeld.de,{image:given.image??"",seconds:String(Math.round(spent/1000))})+(diagnostic?"\n"+diagnostic:""));}
  given.check();
  await given.port.sleep(policy.backingPollMilliseconds);
 }
}
/** 🔭️ Reports an attached backing, or one the census (the system call on macOS, `lsof` where it gives no answer) shows another process than `ownPid` holding, as held, including an incomplete census. An exact owner can supply `verifyRelease` to recover an unmounted attachment with a polite detach. */
export function createNativeImageBackingProbeV1(given:Readonly<{image:string;run:NativeImageCommandRunnerV1;ownPid?:number;verifyRelease?:()=>Promise<void>;census?:NativeImageFileCensusV1}>):Readonly<{held():Promise<boolean>;release():Promise<boolean>;diagnostic():string|undefined}>{
 const own=given.ownPid??process.pid;let diagnostic:string|undefined;
 return Object.freeze({async release(){
  const verify=given.verifyRelease;
  if(verify===undefined)return false;
  const ports={run:imageRunOfThrowingV1(given.run)},image=realPathV1(given.image),rows=await listDiskImagesAsyncV1(ports);
  const matches=rows?.filter(row=>row.image===image);
  if(matches?.length!==1||matches[0]!.mounts.length!==0)return false;
  const device=matches[0]!.devices[0];
  if(device===undefined)return false;
  try{return(await detachUnmountedDiskImageAsyncV1({image,device,verify},ports)).detached;}catch{return false;}
 },diagnostic:()=>diagnostic,async held(){
  diagnostic=undefined;
  const rows=await listDiskImagesAsyncV1({run:imageRunOfThrowingV1(given.run)}),target=realPathV1(given.image);
  if(rows===undefined){diagnostic="Image inventory unavailable / Abbildinventar nicht verfügbar";return true;}const attached=rows.filter(row=>row.image===target);
  if(attached.length>0){diagnostic=("Attached / Angehängt: "+JSON.stringify(attached)).slice(0,policy.maximumDiagnosticCharacters);return true;}
  const pids=(given.census??nativeImageSystemCensusV1)(given.image);
  if(pids!==undefined){const others=pids.filter(pid=>pid!==own);if(others.length>0)diagnostic=("Held open by / Offen gehalten von: "+others.join(", ")).slice(0,policy.maximumDiagnosticCharacters);return others.length>0;}
  let text="";
  try{text=await given.run(policy.holderProgram,policy.backingHolderArguments.map(part=>fill(part,{image:given.image})),undefined,backingExpected);}
  catch(error){diagnostic=(error instanceof Error?error.message:String(error)).slice(0,policy.maximumDiagnosticCharacters);return true;}
  const holders=parseNativeImageHoldersV1(text).filter(row=>row.pid!==own);
  if(holders.length>0)diagnostic=("Held open by / Offen gehalten von: "+holders.map(row=>`${row.pid} ${row.command}`).join(", ")).slice(0,policy.maximumDiagnosticCharacters);
  return holders.length>0;
 }});
}
