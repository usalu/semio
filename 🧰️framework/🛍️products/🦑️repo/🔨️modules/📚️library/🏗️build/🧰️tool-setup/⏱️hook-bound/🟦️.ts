import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** ⏱️ The authored step rule of a tool hook: heartbeat and derived bound per step. @see ./🧬️schema/🔣️.json */
export const TOOL_HOOK_POLICY_V1=schema.definitions.Policy.const;
const texts=schema.definitions.Texts.const;
/** 🪪️ Admits only a fixed phase line authored by the pinned Tectonic verifier. */
export function toolHookSafePhaseV1(tool:string,step:string,line:string):string|undefined{return tool==="tectonic"&&step==="verify"&&(schema.definitions.TectonicPhases.const as readonly string[]).includes(line)?line:undefined;}
/** 🪪️ A fixed parent-owned boundary; it contains no child text or paths. */
export function toolHookParentPhaseV1(index:0|1|2|3):string{return schema.definitions.TectonicParentPhases.const[index]!;}
/** 🔎️ Recognizes only parent-owned boundary lines in the tools failure log. */
export function toolHookSafeParentPhaseV1(line:string):string|undefined{return (schema.definitions.TectonicParentPhases.const as readonly string[]).includes(line)?line:undefined;}
const fill=(text:string,values:Readonly<Record<string,string|number>>):string=>text.replace(/\{(\w+)\}/gu,(_,name:string)=>String(values[name]??""));

/** 🚫️ The typed refusal of a tool hook that did not finish within its bound: names the tool, the step, the script and the bound in English and German, rendered by the CLI boundary as itself (class `tool-hook-timeout`). */
export class ToolHookTimeoutV1 extends Error{
 readonly texts:Readonly<{en:string;de:string}>;
 readonly tool: string;
 readonly step: keyof typeof TOOL_HOOK_POLICY_V1.steps;
 readonly script: string;
 readonly boundMilliseconds: number;
 constructor(tool:string,step:keyof typeof TOOL_HOOK_POLICY_V1.steps,script:string,boundMilliseconds:number){
  const values={tool,step:TOOL_HOOK_POLICY_V1.steps[step].en,script,bound:Math.round(boundMilliseconds/1000)},german={...values,step:TOOL_HOOK_POLICY_V1.steps[step].de};
  super(fill(texts.timeout.en,values)); this.tool=tool;this.step=step;this.script=script;this.boundMilliseconds=boundMilliseconds;this.name="ToolHookTimeout";
  this.texts=Object.freeze({en:fill(texts.timeout.en,values),de:fill(texts.timeout.de,german)});
 }
}

/** 🛑️ The typed state of a hook that waited its whole queue bound for host capacity: the memory guard holds the machine and names who holds the memory; it is not a failure of the tool (class `tool-hook-held`), tools already verified keep their receipts and the next run continues at the waiting tool. */
export class ToolHookHeldV1 extends Error{
 readonly texts:Readonly<{en:string;de:string}>;
 readonly tool: string;
 readonly script: string;
 readonly consumer: string;
 readonly waitedSeconds: number;
 constructor(tool:string,script:string,consumer:string,waitedSeconds:number){
  const values={tool,script,consumer,seconds:waitedSeconds};
  super(fill(texts.heldRefusal.en,values)); this.tool=tool;this.script=script;this.consumer=consumer;this.waitedSeconds=waitedSeconds;this.name="ToolHookHeld";
  this.texts=Object.freeze({en:fill(texts.heldRefusal.en,values),de:fill(texts.heldRefusal.de,values)});
 }
}

/** 🔌️ The ports of the bound: the clock, the timers and the line sink, all replaceable so the law runs without waiting; `held` names the consumer the memory guard waits for (`undefined` while it holds nothing) and `queuedSince` keeps the first moment of the queue across attempts. */
export type ToolHookPortsV1=Readonly<{say?:(line:string)=>void;now?:()=>number;boundMilliseconds?:number;queueBoundMilliseconds?:number;heartbeatMilliseconds?:number;held?:()=>Promise<string|undefined>|string|undefined;queuedSince?:Readonly<{read():number|undefined;write(sinceMs:number):void;clear():void}>}>;

/** 🚦️ What a hook says about its own wait: `queued` before it asks for host capacity, `admitted` once it may run; the bound of the step counts only from `admitted`. */
export type ToolHookPhaseV1=Readonly<{queued():void;admitted():void}>;

/** 🪜️ Runs one tool hook as a declared step: a heartbeat line in both languages every `heartbeatMilliseconds`, and the typed refusal `ToolHookTimeoutV1` when the hook has not finished after its bound, counted from its admission; a hook that waits in the queue for host capacity (`phase.queued()`) is in the step `queue`: it speaks `held by memory guard: <consumer>` while the memory guard holds the machine, its wait counts from the first time the machine queued it (`queuedSince`, also across attempts) and ends only with the typed state `ToolHookHeldV1` after the queue bound; the hook receives a signal that fires on the caller's cancellation, on the bound and on the queue bound, and a cancellation of the caller is passed through unchanged and keeps the queue age. */
export async function runToolHookBoundedV1<T>(request:Readonly<{tool:string;step:keyof typeof TOOL_HOOK_POLICY_V1.steps;script:string;signal:AbortSignal}>,run:(signal:AbortSignal,phase:ToolHookPhaseV1)=>Promise<T>,ports:ToolHookPortsV1={}):Promise<T>{
 const row=TOOL_HOOK_POLICY_V1.steps[request.step],queue=TOOL_HOOK_POLICY_V1.steps.queue,bound=ports.boundMilliseconds??row.boundMilliseconds,queueBound=ports.queueBoundMilliseconds??queue.boundMilliseconds,beat=ports.heartbeatMilliseconds??TOOL_HOOK_POLICY_V1.heartbeatMilliseconds,now=ports.now??Date.now,say=ports.say??((line:string)=>{process.stderr.write(line+"\n");});
 const controller=new AbortController();
 const forward=():void=>controller.abort(request.signal.reason);
 if(request.signal.aborted)forward();else request.signal.addEventListener("abort",forward,{once:true});
 let started=now(),queuedAt:number|undefined,marked=false,timer:ReturnType<typeof setTimeout>|undefined,beating=false,stop:(failure:Error)=>void=()=>undefined;
 const expiry=new Promise<never>((_,reject)=>{stop=failure=>{controller.abort(failure);reject(failure);};});
 const arm=():void=>{clearTimeout(timer);timer=setTimeout(()=>{stop(new ToolHookTimeoutV1(request.tool,request.step,request.script,bound));},bound);};
 const phase:ToolHookPhaseV1={
  queued(){
   if(queuedAt!==undefined)return;
   const first=ports.queuedSince?.read();marked=first!==undefined;queuedAt=first??now();
   clearTimeout(timer);
   timer=setTimeout(()=>{void Promise.resolve(ports.held?.()).catch(()=>undefined).then(consumer=>{ports.queuedSince?.clear();stop(new ToolHookHeldV1(request.tool,request.script,consumer??"-",Math.round((now()-queuedAt!)/1000)));});},Math.max(0,queueBound-(now()-queuedAt)));
  },
  admitted(){
   if(queuedAt===undefined)return;
   queuedAt=undefined;marked=false;ports.queuedSince?.clear();started=now();arm();
  },
 };
 arm();
 const heartbeat=setInterval(()=>{
  const waiting=queuedAt!==undefined;
  if(waiting&&!marked){marked=true;ports.queuedSince?.write(queuedAt!);}
  if(beating)return;
  beating=true;
  void Promise.resolve(waiting?ports.held?.():undefined).catch(()=>undefined).then(consumer=>{
   const step=waiting?queue:row,seconds=Math.round((now()-(waiting?queuedAt??started:started))/1000),values={tool:request.tool,script:request.script,seconds,bound:Math.round((waiting?queueBound:bound)/1000),consumer:consumer??"",step:step.en+" / "+step.de},key=waiting?consumer===undefined?"queued":"held":"waiting";
   for(const language of ["en","de"] as const)say(fill(texts[key][language],values));
  }).finally(()=>{beating=false;});
 },beat);
 const running=run(controller.signal,phase);running.catch(()=>undefined);
 try{const value=await Promise.race([running,expiry]);ports.queuedSince?.clear();return value;}
 finally{clearTimeout(timer);clearInterval(heartbeat);request.signal.removeEventListener("abort",forward);}
}
