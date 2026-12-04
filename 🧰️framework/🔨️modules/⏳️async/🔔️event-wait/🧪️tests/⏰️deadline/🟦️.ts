/** ⏰️ Contract of `withDeadline`: a call ends by its work, its deadline or the outer abort, removes its timer and its one listener on the outer signal on every path (the fixture, checked against the Python asyncio oracle and the runtime's own `AbortSignal.any` + `AbortSignal.timeout`), and twenty thousand calls on one long-lived signal leave neither listeners nor heap growth.
 * @see ../../🟦️.ts
 * @see ./🔣️.json
 * @see ./🐍️.py */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {heapStats} from "bun:jsc";
import {withDeadline} from "../../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

type RowV1=(typeof fixture.rows)[number];

/** 👂️ An abort controller whose signal counts the abort listeners registered on it now. */
const countedController=():{controller:AbortController;listening:()=>number}=>{
 const controller=new AbortController(),signal=controller.signal,live=new Set<unknown>(),add=signal.addEventListener.bind(signal),remove=signal.removeEventListener.bind(signal);
 signal.addEventListener=((type:string,listener:EventListenerOrEventListenerObject,options?:AddEventListenerOptions|boolean)=>{if(type==="abort")live.add(listener);add(type,listener,options);}) as typeof signal.addEventListener;
 signal.removeEventListener=((type:string,listener:EventListenerOrEventListenerObject,options?:EventListenerOptions|boolean)=>{if(type==="abort")live.delete(listener);remove(type,listener,options);}) as typeof signal.removeEventListener;
 return {controller,listening:()=>controller.signal.aborted?0:live.size};
};

/** 🛠️ The work of a row: finishes after `workMilliseconds`, or rejects with the reason when its signal aborts first. */
const workOf=(row:RowV1)=>(signal:AbortSignal):Promise<string>=>new Promise<string>((done,fail)=>{
 if(signal.aborted){fail(signal.reason);return;}
 const timer=row.workMilliseconds===null?undefined:setTimeout(()=>{signal.removeEventListener("abort",abort);done("work");},row.workMilliseconds);
 const abort=()=>{if(timer!==undefined)clearTimeout(timer);fail(signal.reason);};
 signal.addEventListener("abort",abort,{once:true});
});
const causeOf=(error:unknown):string=>(error as {name?:string})?.name==="TimeoutError"?"timeout":"abort";

/** 🏃️ Plays one row with `run` (the helper or the runtime's composite) and answers what ended its last call and how many listeners are left. */
async function play(row:RowV1,run:(milliseconds:number,signal:AbortSignal,work:(signal:AbortSignal)=>Promise<string>)=>Promise<string>):Promise<{endedBy:string;listenersLeft:number}>{
 const {controller,listening}=countedController();
 if(row.aborted)controller.abort(new Error("cancelled"));
 let endedBy="work";
 for(let turn=0;turn<row.turns;turn++){
  const abortTimer=row.abortAfterMilliseconds===null||turn<row.turns-1?undefined:setTimeout(()=>controller.abort(new Error("cancelled")),row.abortAfterMilliseconds);
  endedBy=await run(row.deadlineMilliseconds??Infinity,controller.signal,workOf(row)).catch(causeOf);
  if(abortTimer!==undefined)clearTimeout(abortTimer);
 }
 return {endedBy,listenersLeft:listening()};
}

const oracle=(()=>{
 const python=Bun.which("python3")??Bun.which("python");
 const run=spawnSync(python!,["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 return run.status===0?JSON.parse(run.stdout) as {name:string;actual:unknown}[]:undefined;
})();

for(const row of fixture.rows)test(row.name,async()=>{
 const actual=await play(row,withDeadline);
 expect(actual).toEqual(row.expected);
 expect(oracle,"the Python oracle ran").toBeDefined();
 expect(oracle!.find(entry=>entry.name===row.name)!.actual,"the Python oracle").toEqual(actual);
},30000);

test("the runtime's own composite (AbortSignal.any of AbortSignal.timeout and the outer signal) ends every single-call row by the same cause",async()=>{
 const composite=(milliseconds:number,signal:AbortSignal,work:(signal:AbortSignal)=>Promise<string>)=>work(Number.isFinite(milliseconds)?AbortSignal.any([AbortSignal.timeout(milliseconds),signal]):signal);
 for(const row of fixture.rows.filter(row=>row.turns===1))expect((await play(row,composite)).endedBy,row.name).toBe(row.expected.endedBy);
});

test("twenty thousand calls on one long-lived signal leave no listener and no heap growth",async()=>{
 const {controller,listening}=countedController(),call=()=>withDeadline(60000,controller.signal,async signal=>signal.aborted);
 for(let turn=0;turn<1000;turn++)await call();
 Bun.gc(true);const before=heapStats();
 for(let turn=0;turn<20000;turn++)await call();
 Bun.gc(true);const after=heapStats();
 expect(listening()).toBe(0);
 expect(after.heapSize-before.heapSize,"heap growth after 20 000 calls").toBeLessThan(2*1048576);
 expect(after.objectCount-before.objectCount,"objects left after 20 000 calls").toBeLessThan(2000);
},60000);
