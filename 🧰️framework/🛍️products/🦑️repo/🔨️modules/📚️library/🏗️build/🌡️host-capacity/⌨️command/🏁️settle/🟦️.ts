import {spawnSync} from "node:child_process";
import {fstatSync,readdirSync} from "node:fs";
import policy from "./🔣️.json" with {type:"json"};

/** ⛳️ The points after the end of a command at which `capacity run` still works, each with its own bound: `ended` (the grant is given back and children are stopped), `recording` (the scheduler records the result, which waits for its lock behind other runs) and `returned` (nothing is left to wait for). */
export type CapacitySettlePhaseV1=keyof typeof policy.limitsMilliseconds;

/** ⛳️ What the wrapper reports: a child starts (`started`), the command ended with its status (`exited`), the run returned and its result is being recorded (`recording`), nothing is left (`returned`). */
export type CapacitySettleV1=Readonly<{started:()=>void;exited:(status:number)=>void;recording:(status:number)=>void;returned:(status:number)=>void}>;

/** 🔎️ Names what keeps this process alive: the live timers, sockets, watchers and child processes of the runtime (`bun:jsc`; Bun answers `process.getActiveResourcesInfo` with an empty list), the descriptors beyond the three standard streams and the running children of the operating system; counts by name, `undefined` when the runtime names none.
 * @see https://bun.sh/reference/bun/jsc/heapStats */
export function capacityHeldResourcesV1(pid:number=process.pid):Readonly<Record<string,number>>|undefined{
 const held:Record<string,number>={};
 const add=(name:string,count=1):void=>{if(count>0)held[name]=(held[name]??0)+count;};
 const jsc=(process as {getBuiltinModule?:(id:string)=>{heapStats?:()=>{protectedObjectTypeCounts:Record<string,number>}}|undefined}).getBuiltinModule?.("bun:jsc");
 if(jsc?.heapStats===undefined)return undefined;
 const counts=jsc.heapStats().protectedObjectTypeCounts;
 for(const name of policy.resources)add(name,counts[name]??0);
 if(process.platform==="win32")return held;
 try{for(const name of readdirSync("/dev/fd")){const descriptor=Number(name);if(descriptor<3)continue;try{const facts=fstatSync(descriptor);add(facts.isSocket()?"socket":facts.isFIFO()?"pipe":"file");}catch{}}}catch{}
 const table=spawnSync("ps",["-A","-o","pid=,ppid="],{encoding:"utf8",timeout:policy.statsTimeoutMilliseconds});
 add("children",String(table.stdout??"").split("\n").map(row=>row.trim().split(/\s+/u).map(Number)).filter(([child,parent])=>parent===pid&&child!==table.pid).length);
 return held;
}

/** 🗣️ The line of one fired bound in English and German: how long, after what, with which status and what still held the process. */
export function capacitySettleLineV1(input:Readonly<{milliseconds:number;phase:CapacitySettlePhaseV1;status:number;held:Readonly<Record<string,number>>|undefined}>):string{
 return (["en","de"] as const).map(language=>{
  const names=policy.texts.names[language] as Readonly<Record<string,string>>;
  const held=input.held===undefined?names.unknown!:Object.keys(input.held).length===0?names.nothing!:Object.entries(input.held).map(([name,count])=>`${names[name]??name} ${count}`).join(", ");
  const values:Record<string,string>={seconds:String(Math.round(input.milliseconds/1000)),phase:policy.texts.phases[language][input.phase],status:String(input.status),held};
  return policy.texts.line[language].replace(/\{([a-z]+)\}/gu,(_,key:string)=>values[key]!);
 }).join(" / ");
}

/** ⛳️ The terminal path of `capacity run`: from the end of the command an unreferenced timer bounds each phase that is left; a wrapper that ends by itself never feels it, and a new child disarms it, so a running command is never cut. A wrapper still alive at a bound says in both languages what held it, on its error stream and so into the run record, and leaves with the status of its command once its own output has stopped draining. Only the owner of the process creates one.
 * @see https://bun.sh/docs/api/spawn */
export function createCapacitySettleV1(ports:Readonly<{milliseconds?:number;limits?:Partial<Record<CapacitySettlePhaseV1,number>>;exit?:(status:number)=>void;write?:(line:string)=>void;held?:()=>Readonly<Record<string,number>>|undefined;buffered?:()=>number}>={}):CapacitySettleV1{
 const limits={...policy.limitsMilliseconds,...ports.milliseconds===undefined?{}:{ended:ports.milliseconds,recording:ports.milliseconds,returned:ports.milliseconds},...ports.limits};
 const exit=ports.exit??((status:number)=>process.exit(status)),write=ports.write??((line:string)=>{process.stderr.write(line+"\n");}),buffered=ports.buffered??(()=>process.stdout.writableLength+process.stderr.writableLength);
 let timer:ReturnType<typeof setTimeout>|undefined,phase:CapacitySettlePhaseV1="ended",code=0,armed=false,left=Infinity;
 const fire=():void=>{
  const waiting=buffered();
  if(waiting>0&&waiting<left){left=waiting;arm();return;}
  let held:Readonly<Record<string,number>>|undefined;
  try{held=(ports.held??capacityHeldResourcesV1)();}catch{}
  try{write(capacitySettleLineV1({milliseconds:limits[phase],phase,status:code,held}));}catch{}
  armed=false;exit(code);
 };
 const arm=():void=>{clearTimeout(timer);timer=setTimeout(fire,limits[phase]);timer.unref();};
 const enter=(next:CapacitySettlePhaseV1,status:number):void=>{phase=next;code=status;left=Infinity;armed=true;arm();};
 return Object.freeze({
  started:()=>{armed=false;clearTimeout(timer);},
  exited:(status:number)=>enter("ended",status),
  recording:(status:number)=>{if(armed)enter("recording",status);},
  returned:(status:number)=>{if(armed)enter("returned",status);},
 });
}
