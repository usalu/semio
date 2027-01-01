/** 🚪️ The compile gate in the release path of closed sets: whether a set may leave, asked without waiting. A gate runs once per content of the members off the caller's path; a run whose content is gone is cancelled and its verdict dropped.
 * A red answer holds until a member or a file it names (of the names check: also the importer) changes; an answer without a verdict (`unchecked`, after the wait of the policy) frees this gate only, for that content. What compiles, and where, is behind `GatePortsV1`.
 * @see ../🟦️.ts `runGateV1`
 * @see ../../🧬️schema/🔣️.json `CompileReleaseFixture` */
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import type {GroupHowV1,GroupProblemV1} from "../../🟦️.ts";
import {GATE_POLICY_V1,runGateV1,type GatePortsV1,type GateProgressV1,type GateVerdictV1} from "../🟦️.ts";

export type CompileStateV1=Readonly<{state:"passed"|"unchecked"|"pending"|"red";reason:string;problems:readonly GroupProblemV1[]}>;
/** 🚦️ `peek` answers now and starts what is missing, `known` only answers, `settle` waits for the answer and tells the progress, `changed` hears every new answer. */
export type CompileGateV1=Readonly<{peek(members:readonly string[]):CompileStateV1;known(members:readonly string[]):CompileStateV1;settle(members:readonly string[],signal?:AbortSignal,progress?:(event:GateProgressV1)=>void):Promise<CompileStateV1>;changed(listener:()=>void):void;stop():void}>;

const pending:CompileStateV1=Object.freeze({state:"pending",reason:"pending",problems:Object.freeze([])});

/** ⚖️ What a verdict of the gate means for a release: a stale one says nothing, a red one keeps its problems, marked as compile findings; those of the names check keep their importer. */
export function compileStateV1(verdict:GateVerdictV1):CompileStateV1{
 if(verdict.kind==="stale")return pending;
 const named=verdict.reason==="names"||verdict.reason==="taxonomy"||verdict.reason==="frozen",mark=verdict.reason==="lockUnfit"?"lock":"compile";
 return{state:verdict.kind,reason:verdict.reason,problems:verdict.kind!=="red"?[]:verdict.problems.map(({path,reason})=>({path,reason:`${mark}:${named?reason:reason.replace(/\s+/gu," ").replaceAll(" <- "," ").slice(0,200)}`}))};
}

/** 🏷️ How a set that the gate lets go is counted: `passed`, or `unchecked` with why; `undefined` while it stays. */
export const compileHowV1=(found:CompileStateV1):Readonly<{how:GroupHowV1;reason:string}>|undefined=>found.state==="passed"||found.state==="unchecked"?{how:found.state,reason:found.reason}:undefined;

type Answer=CompileStateV1&Readonly<{seen:string;named:readonly string[]}>;
type Run=Readonly<{members:readonly string[];controller:AbortController;done:Promise<void>;listeners:Set<(event:GateProgressV1)=>void>}>;

/** 🏗️ Opens the compile gate of one worktree over the ports of each set; answers are kept in memory, so a restart asks again. A gate that `insists` takes no missing verdict for an answer: the set stays `pending` with the cause as its reason and is asked for again. */
export function compileGateV1(root:string,portsFor:(members:readonly string[])=>GatePortsV1,now:()=>number=Date.now,insists=false):CompileGateV1{
 const answers=new Map<string,Answer>(),running=new Map<string,Run>(),failed=new Map<string,number>(),causes=new Map<string,string>();
 let listener=():void=>{};
 const digest=(paths:readonly string[]):string=>createHash("sha256").update(JSON.stringify([...paths].sort().map(path=>{try{return [path,createHash("sha256").update(readFileSync(join(root,path))).digest("hex")];}catch{return [path,null];}}))).digest("hex");
 const start=(key:string,members:readonly string[]):void=>{
  for(const[other,run]of running)if(other!==key&&run.members.some(path=>members.includes(path))){run.controller.abort();running.delete(other);}
  const controller=new AbortController(),{signal}=controller,listeners=new Set<(event:GateProgressV1)=>void>();
  const done=Promise.resolve().then(()=>runGateV1({group:key,members},{...portsFor(members),progress:event=>{for(const hear of listeners)hear(event);}},signal)).then(verdict=>{
   if(signal.aborted)return;
   running.delete(key);
   const found=compileStateV1(verdict),named=found.problems.flatMap(row=>[row.path,...row.reason.split(" <- ").slice(1)]);
   if(insists&&found.state==="unchecked"&&found.reason!=="uncheckedTaxonomy"){failed.set(key,now());causes.set(key,found.reason);}
   else if(found.state!=="pending")answers.set(key,{...found,named,seen:digest(named)});
   listener();
  },()=>{if(!signal.aborted){running.delete(key);failed.set(key,now());listener();}});
  running.set(key,{members,controller,done,listeners});
 };
 const look=(members:readonly string[],run:boolean):CompileStateV1=>{
  const key=digest(members),answer=answers.get(key);
  if(answer!==undefined&&(answer.state!=="red"||digest(answer.named)===answer.seen))return{state:answer.state,reason:answer.reason,problems:answer.problems};
  answers.delete(key);
  if(run&&!running.has(key)&&now()-(failed.get(key)??-Infinity)>=GATE_POLICY_V1.retryMs)start(key,members);
  const reason=causes.get(key);
  return reason===undefined?pending:{...pending,reason};
 };
 return{
  peek:members=>look(members,true),
  known:members=>look(members,false),
  async settle(members,signal,progress){
   const stop=():void=>{for(const run of running.values())run.controller.abort();running.clear();};
   signal?.addEventListener("abort",stop,{once:true});
   try{
    for(;;){
     signal?.throwIfAborted();
     const found=look(members,true),run=running.get(digest(members));
     if(found.state!=="pending"||run===undefined)return found;
     if(progress!==undefined)run.listeners.add(progress);
     await Promise.race([run.done,new Promise<void>(done=>signal?.addEventListener("abort",()=>done(),{once:true}))]);
    }
   }finally{signal?.removeEventListener("abort",stop);}
  },
  changed:next=>{listener=next;},
  stop(){for(const run of running.values())run.controller.abort();running.clear();}
 };
}
