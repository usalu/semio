/** 🔗️ Contract of `followAbort`: a controller follows the abort of a source signal (its reason, at once when already aborted) until the follow is released, and a released follow leaves no listener on the source (the fixture, checked against the Python oracle and the runtime's own `AbortSignal.any`).
 * @see ../../🟦️.ts
 * @see ./🔣️.json
 * @see ./🐍️.py */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {heapStats} from "bun:jsc";
import {followAbort} from "../../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

type RowV1=(typeof fixture.rows)[number];
type FollowV1=(controller:AbortController,signal:AbortSignal)=>()=>void;

/** 👂️ An abort controller whose signal counts the abort listeners registered on it now. */
const countedController=():{controller:AbortController;listening:()=>number}=>{
 const controller=new AbortController(),signal=controller.signal,live=new Set<unknown>(),add=signal.addEventListener.bind(signal),remove=signal.removeEventListener.bind(signal);
 signal.addEventListener=((type:string,listener:EventListenerOrEventListenerObject,options?:AddEventListenerOptions|boolean)=>{if(type==="abort")live.add(listener);add(type,listener,options);}) as typeof signal.addEventListener;
 signal.removeEventListener=((type:string,listener:EventListenerOrEventListenerObject,options?:EventListenerOptions|boolean)=>{if(type==="abort")live.delete(listener);remove(type,listener,options);}) as typeof signal.removeEventListener;
 return {controller,listening:()=>controller.signal.aborted?0:live.size};
};

/** 🏃️ Plays one row with a follow implementation and answers the state of the last controller and the listeners left on the source. */
function play(row:RowV1,follow:FollowV1):RowV1["expected"]{
 const {controller:source,listening}=countedController(),reason=new Error("source reason");
 if(row.abortedBefore)source.abort(reason);
 let last=new AbortController();
 for(let turn=0;turn<row.turns;turn++){last=new AbortController();const release=follow(last,source.signal);if(row.release)release();}
 if(row.abortSource)source.abort(reason);
 return {controllerAborted:last.signal.aborted,reasonForwarded:last.signal.aborted&&last.signal.reason===reason,listenersLeft:listening()};
}

const oracle=(()=>{
 const run=spawnSync("python3",[join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 return run.status===0?JSON.parse(run.stdout) as {name:string;actual:unknown}[]:undefined;
})();

for(const row of fixture.rows)test(row.name,()=>{
 const actual=play(row,followAbort);
 expect(actual).toEqual(row.expected);
 expect(oracle,"the Python oracle ran").toBeDefined();
 expect(oracle!.find(entry=>entry.name===row.name)!.actual,"the Python oracle").toEqual(actual);
});

test("the runtime's own composite (AbortSignal.any of the source) forwards the same abort and reason on every unreleased single row",()=>{
 const composite:FollowV1=(controller,signal)=>{const any=AbortSignal.any([signal]);if(any.aborted)controller.abort(any.reason);else any.addEventListener("abort",()=>controller.abort(any.reason),{once:true});return ()=>{};};
 for(const row of fixture.rows.filter(row=>row.turns===1&&!row.release)){const {controllerAborted,reasonForwarded}=play(row,composite);expect({controllerAborted,reasonForwarded},row.name).toEqual({controllerAborted:row.expected.controllerAborted,reasonForwarded:row.expected.reasonForwarded});}
});

test("twenty thousand released follows on one long-lived signal leave no listener and no heap growth",()=>{
 const {controller,listening}=countedController(),call=()=>{const own=new AbortController();followAbort(own,controller.signal)();};
 for(let turn=0;turn<1000;turn++)call();
 Bun.gc(true);const before=heapStats();
 for(let turn=0;turn<20000;turn++)call();
 Bun.gc(true);const after=heapStats();
 expect(listening()).toBe(0);
 expect(after.heapSize-before.heapSize,"heap growth after 20 000 follows").toBeLessThan(2*1048576);
 expect(after.objectCount-before.objectCount,"objects left after 20 000 follows").toBeLessThan(2000);
});
