/** 🛰️ Fleet-only placement of one unit: a unit no worker took waits for one and goes back to the queue at a bound instead of compiling here, a unit no worker can ever take compiles here as before, and while a wrapper only waits for a worker it lends its Cargo job token to the pool, so the clients in flight follow the free slots of the fleet and not the cores of this machine.
 * @see ./🧪️tests/🟦️.ts */
import {spawn} from "node:child_process";
import {randomBytes} from "node:crypto";
import {closeSync,constants,mkdirSync,openSync,readdirSync,readFileSync,rmSync,writeFileSync,writeSync} from "node:fs";
import {join} from "node:path";
import {jobserverEndpointV1} from "../🎰️jobserver/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

type Environment=Readonly<Record<string,string|undefined>>;
export const FLEET_ONLY_POLICY_V1=schema.definitions.Policy.const;
const policy=FLEET_ONLY_POLICY_V1;

/** 🧭️ Whether a declined offer keeps the unit on the fleet: every reason does except the ones no later offer can lift. */
export const fleetOnlyKeepsV1=(reason:string):boolean=>!policy.permanentReasons.includes(reason);

/** 💬️ One message of the placement in both languages. */
export function fleetOnlyTextV1(name:keyof typeof schema.definitions.Messages.const,values:Readonly<Record<string,string|number>>,tag=""):string{
 return (["en","de"] as const).map(language=>tag+schema.definitions.Messages.const[name][language].replace(/\{(\w+)\}/gu,(_,key:string)=>String(values[key]??""))).join(" / ");
}

/** 🌊️ How many wrappers of this machine may wait without a job token now: a ramp from the start of the wave, never above the free fleet slots, the upload cap or what the memory above the floor carries at the margin of one client. */
export function lentAllowanceV1(facts:Readonly<{freeSlots:number;waveMilliseconds:number;availableMegabytes:number}>):number{
 const lend=policy.lend,ramp=lend.initialClients+lend.stepClients*Math.floor(Math.max(0,facts.waveMilliseconds)/lend.stepMilliseconds);
 return Math.max(0,Math.min(ramp,facts.freeSlots,lend.maximumClients,Math.floor((facts.availableMegabytes-lend.floorMegabytes)/lend.clientMegabytes)));
}

const alive=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch(error){return (error as NodeJS.ErrnoException).code==="EPERM";}};

/** 🐚️ The keeper of one lent token, in POSIX shell and reparented out of the lender's process tree: it waits until the lender's input ends (a take-back, any exit, any signal, `SIGKILL` included), then takes one token out of the pool, removes the lender's marker and closes its output. `$1` is the marker, `$2` the fifo of the pool or nothing for the pipe on descriptor 3, `$3` the write end of that pipe. */
const KEEPER_V1=`[ -n "$3" ] && [ "$3" -gt 3 ] && [ "$3" -le 9 ] && eval "exec $3>&-"
exec 4<&0
(
 cat <&4 >/dev/null
 tries=0
 while [ "$tries" -lt 3000 ]; do
  if [ -n "$2" ]; then [ -p "$2" ] || break; dd bs=1 count=1 <>"$2" >/dev/null 2>&1 && break
  else dd bs=1 count=1 <&3 >/dev/null 2>&1 && break; fi
  tries=$((tries+1)); sleep 0.1
 done
 rm -f "$1"
) &`;

/** 🫴️ Gives this process's implicit job token to the pool and answers how to take it back, which must run before the process compiles or ends; a keeper takes it back when the process ends any other way. The lenders of the whole machine share one directory and one allowance: each writes its marker first and withdraws when the markers then exceed it, so racing runs lend less, never more. `undefined` when there is no pool to reach or the allowance is used up. */
export function lendJobTokenV1(environment:Environment,input:Readonly<{directory:string;freeSlots:number;availableMegabytes:number;now?:number}>):(()=>Promise<void>)|undefined{
 const endpoint=jobserverEndpointV1(environment);
 if(endpoint.kind!=="pipe"&&endpoint.kind!=="fifo")return undefined;
 const directory=join(input.directory,policy.lend.directory),now=input.now??Date.now();
 let marker:string|undefined,opened:number|undefined;
 try{
  mkdirSync(directory,{recursive:true});
  const held=join(directory,`${process.pid}-${randomBytes(6).toString("hex")}`);writeFileSync(held,"");marker=held;
  let live=0;
  for(const name of readdirSync(directory)){
   if(name===policy.lend.sinceFile)continue;
   if(alive(Number(name.split("-")[0])))live++;else rmSync(join(directory,name),{force:true});
  }
  const since=join(directory,policy.lend.sinceFile);
  if(live===1)writeFileSync(since,String(now));
  let started=now;try{started=Number(readFileSync(since,"utf8"))||now;}catch{}
  if(live>lentAllowanceV1({freeSlots:input.freeSlots,waveMilliseconds:now-started,availableMegabytes:input.availableMegabytes})){rmSync(held,{force:true});return undefined;}
  const fifo=endpoint.kind==="fifo"?endpoint.path:"";
  if(fifo!=="")opened=openSync(fifo,constants.O_RDWR|constants.O_NONBLOCK);
  const keeper=spawn("sh",["-c",KEEPER_V1,"keeper",held,fifo,endpoint.kind==="pipe"?String(endpoint.write):""],{stdio:["pipe","pipe","ignore",endpoint.kind==="pipe"?endpoint.read:"ignore"]});
  keeper.on("error",()=>undefined);keeper.stdin!.on("error",()=>undefined);
  if(keeper.pid===undefined)throw Error("keeper");
  writeSync(endpoint.kind==="pipe"?endpoint.write:opened!,"+");
  if(opened!==undefined)closeSync(opened);
  const taken=new Promise<void>(done=>{keeper.stdout!.on("close",()=>done());keeper.stdout!.resume();});
  return()=>{keeper.stdin!.end();return taken;};
 }catch{if(opened!==undefined)closeSync(opened);if(marker)rmSync(marker,{force:true});return undefined;}
}

export type FleetOnlyOfferV1<T>=Readonly<{result?:T;declined?:string}>;
export type FleetOnlyPlacementV1<T>=Readonly<{kind:"remote";result:T}|{kind:"local"}|{kind:"requeue";reason:string;waitedMilliseconds:number}|{kind:"cancelled";status:number}>;

/** 🔁️ Offers a unit until a worker takes it: an answer is the result, a permanent decline (or an ineligible unit, which declines nothing) goes local, any other decline pauses (doubling to the maximum) and offers again until the bound, then requeues. The job token is lent for the whole wait, tried again each round while the ramp has no room yet, and taken back before the answer unless a signal interrupts. */
export async function placeFleetOnlyV1<T>(input:Readonly<{unit:string;offer:()=>Promise<FleetOnlyOfferV1<T>>;lend:()=>Promise<(()=>Promise<void>)|undefined>;cancelled:()=>number|undefined;interrupted:Promise<void>;wait:(milliseconds:number)=>Promise<void>;now:()=>number;report:(text:string)=>void}>):Promise<FleetOnlyPlacementV1<T>>{
 const started=input.now();let reclaim:(()=>Promise<void>)|undefined,pause=policy.retryPauseMilliseconds;
 try{
  for(;;){
   reclaim??=await input.lend();
   const offer=await input.offer(),stopped=input.cancelled();
   if(offer.result!==undefined)return{kind:"remote",result:offer.result};
   if(stopped!==undefined)return{kind:"cancelled",status:stopped};
   if(offer.declined===undefined||!fleetOnlyKeepsV1(offer.declined))return{kind:"local"};
   const waited=input.now()-started;
   if(waited>=policy.waitMaximumMilliseconds)return{kind:"requeue",reason:offer.declined,waitedMilliseconds:waited};
   const next=Math.min(pause,policy.waitMaximumMilliseconds-waited);
   input.report(fleetOnlyTextV1("waiting",{unit:input.unit,reason:offer.declined,seconds:Math.round(next/1000)}));
   await input.wait(next);pause=Math.min(pause*2,policy.retryPauseMaximumMilliseconds);
   const after=input.cancelled();if(after!==undefined)return{kind:"cancelled",status:after};
  }
 }finally{if(reclaim)await Promise.race([reclaim(),input.interrupted]);}
}
