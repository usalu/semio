/** 🚧️ The tool check in the release path of closed sets: whether a set may leave, asked without waiting. A check runs once per content of the members, one at a time and off the caller's path; a check whose content is gone is cancelled.
 * A red answer holds until a file it names changes, a check that cannot run holds and is tried again. What the tools reach and the check itself are ports.
 * @see ./🧬️schema/🔣️.json
 * @see ./🏃️run/📜️script.ts */
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import type {GroupProblemV1} from "../🟦️.ts";
import schema from "./🧬️schema/🔣️.json";

export const TOOL_GATE_POLICY_V1=Object.freeze(schema.definitions.Policy.const);
/** 🐞️ One finding and the file it points at. */
export type ToolProblemV1=GroupProblemV1&Readonly<{target:string|null}>;
export type ToolStateV1=Readonly<{state:"passed"|"pending"|"red"|"unavailable";problems:readonly GroupProblemV1[]}>;
/** 🔌️ `reaches` says whether the repo tools reach a file, `check` runs the tool check over the members on the live tree; both throw when they cannot tell. */
export type ToolGatePortsV1=Readonly<{reaches(path:string):boolean;check(members:readonly string[],signal:AbortSignal):Promise<readonly ToolProblemV1[]>}>;
/** 🚦️ `peek` answers now and starts what is missing, `known` only answers, `settle` waits for the answer, `changed` hears every new answer. */
export type ToolGateV1=Readonly<{reaches(members:readonly string[]):boolean;peek(members:readonly string[]):ToolStateV1;known(members:readonly string[]):ToolStateV1;settle(members:readonly string[],signal?:AbortSignal):Promise<ToolStateV1>;changed(listener:()=>void):void;stop():void}>;

type Answer=ToolStateV1&Readonly<{atMs:number;named:readonly string[];seen:string}>;
type Running=Readonly<{members:readonly string[];controller:AbortController;done:Promise<void>}>;

const passed:ToolStateV1=Object.freeze({state:"passed",problems:Object.freeze([])}),pending:ToolStateV1=Object.freeze({state:"pending",problems:Object.freeze([])});

/** 🏗️ Opens the gate of one worktree; it keeps its answers in memory. */
export function toolGateV1(root:string,ports:ToolGatePortsV1,options:Readonly<{now?:()=>number;retryMs?:number}>={}):ToolGateV1{
 const now=options.now??Date.now,retry=options.retryMs??TOOL_GATE_POLICY_V1.retryMilliseconds,answers=new Map<string,Answer>(),running=new Map<string,Running>();
 let turn:Promise<unknown>=Promise.resolve(),listener=():void=>{};
 const digest=(paths:readonly string[]):string=>createHash("sha256").update(JSON.stringify([...paths].sort().map(path=>{try{return [path,createHash("sha256").update(readFileSync(join(root,path))).digest("hex")];}catch{return [path,null];}}))).digest("hex");
 const reaches=(members:readonly string[]):boolean=>{try{return members.some(path=>ports.reaches(path));}catch{return true;}};
 const unavailable=(members:readonly string[],error:unknown):ToolStateV1=>({state:"unavailable",problems:[{path:members[0]!,reason:`check-unavailable <- ${members[0]}: ${String((error as Error)?.message??error).replace(/\s+/gu," ").replaceAll(" <- "," ").slice(0,200)}`}]});
 const start=(key:string,members:readonly string[]):void=>{
  for(const[other,run]of running)if(other!==key&&run.members.some(path=>members.includes(path))){run.controller.abort();running.delete(other);}
  const controller=new AbortController(),{signal}=controller;
  const done=turn.then(async()=>{
   if(signal.aborted)return;
   const cancelled=new Promise<never>((_,reject)=>signal.addEventListener("abort",()=>reject(signal.reason),{once:true}));
   let answer:Answer;
   try{
    for(const path of members)ports.reaches(path);
    const problems=await Promise.race([ports.check(members,signal),cancelled]),named=[...new Set(problems.flatMap(row=>row.target===null?[row.path]:[row.path,row.target]))];
    answer={state:problems.length===0?"passed":"red",problems:problems.map(({path,reason})=>({path,reason})),atMs:now(),named,seen:digest(named)};
   }catch(error){
    if(signal.aborted)return;
    answer={...unavailable(members,error),atMs:now(),named:[],seen:""};
   }
   if(signal.aborted)return;
   answers.set(key,answer);running.delete(key);listener();
  });
  turn=done.catch(()=>{});
  running.set(key,{members,controller,done});
 };
 const look=(members:readonly string[],run:boolean):ToolStateV1=>{
  if(!reaches(members))return passed;
  const key=digest(members),answer=answers.get(key);
  const old=answer===undefined||answer.state==="red"&&digest(answer.named)!==answer.seen||answer.state==="unavailable"&&now()-answer.atMs>=retry;
  if(old&&run&&!running.has(key))start(key,members);
  return answer!==undefined&&(!old||answer.state==="unavailable")?{state:answer.state,problems:answer.problems}:pending;
 };
 return{
  reaches,
  peek:members=>look(members,true),
  known:members=>look(members,false),
  async settle(members,signal){
   const stop=():void=>{for(const run of running.values())run.controller.abort();running.clear();};
   signal?.addEventListener("abort",stop,{once:true});
   try{
    for(;;){
     signal?.throwIfAborted();
     const found=look(members,true),run=running.get(digest(members));
     if(run===undefined||found.state==="passed"||found.state==="red")return found;
     await run.done;
    }
   }finally{signal?.removeEventListener("abort",stop);}
  },
  changed:next=>{listener=next;},
  stop(){for(const run of running.values())run.controller.abort();running.clear();}
 };
}
