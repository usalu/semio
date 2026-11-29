/** 🤝️ Contract: plans of one command that was split per target share the one read of their slice. Many concurrent plans of different targets load the slice and capture the tree once, every plan gets the task order the combined plan has for its target, a plan that is cancelled leaves alone, the last plan to leave stops the read, a plan of another agent or without the batch reads on its own, and a later command never reuses the tree of an earlier one.
 * @see ../../🔌️ports/🧭️plan/🟨️.mjs
 * @see ../../../🕸️graph/🤝️read-share/🟦️.ts */
import {expect,test} from "bun:test";
import {createGraphPlannerPortV1} from "../../🔌️ports/🧭️plan/🟨️.mjs";

const project=(name:string,targets:Record<string,unknown>)=>({name,root:name,targets,metadata:{}});
const graph={version:1,projects:{a:project("a",{build:{dependsOn:["^build"]},test:{dependsOn:["build"]}}),b:project("b",{build:{dependsOn:["^build"]},test:{dependsOn:["build"]}}),c:project("c",{build:{},test:{dependsOn:["build"]}})},dependencies:[{source:"a",target:"b"},{source:"b",target:"c"}],admission:{selection:{kind:"all"},registry:"r",closure:"c"}};
const pause=(milliseconds:number)=>new Promise<void>(done=>setTimeout(done,milliseconds));

function setup(){
 const calls={slice:0,capture:0,aborted:0};
 const options:Parameters<typeof createGraphPlannerPortV1>[0]={identify:async()=>"k".repeat(64),
  loadSlice:async request=>{calls.slice++;await request.onProgress?.(1,{phase:"load"},true);await pause(30);request.signal?.throwIfAborted();return{graph,generationPin:"g1"};},
  capture:async(request,body)=>{calls.capture++;request.signal?.addEventListener("abort",()=>{calls.aborted++;});const result=await body();return{result,pinned:{revision:{id:"r".repeat(64)},manifest:{digest:"m".repeat(64),entries:[]},pin:{version:1,revision:"r".repeat(64),holder:request.agent??"",expiresMs:1}},probes:0,unstaged:[]} as never;}},planner=createGraphPlannerPortV1(options);
 const plan=async(targets:string[],extra:Record<string,unknown>={})=>{const index=await planner.load({root:"/w",workspace:"w"});return planner.plan({index:index as never,targets,root:"/w",workspace:"w",agent:"agent",arguments:["run-many"],tool:"nx",cursor:"c",batch:"batch-token-1",...extra} as never);};
 return{calls,plan};
}

test("twelve plans of one batch, one target each, load the slice and capture the tree once and each plan equals the combined plan for its target",async()=>{
 const{calls,plan}=setup(),targets=["a:test","b:test","c:test","a:build","b:build","c:build"],ordered=[...targets,...targets];
 const rows=await Promise.all(ordered.map(target=>plan([target])));
 expect(calls).toEqual({slice:1,capture:1,aborted:0});
 const combined=await plan([...targets],{batch:undefined});
 for(const [at,row] of rows.entries()){
  const single=await plan([ordered[at]!],{batch:undefined});
  expect(row.tasks).toEqual(single.tasks);
 }
 expect(rows[0]!.tasks.map(task=>task.id)).toEqual(["c:build","b:build","a:build","a:test"]);
 expect(combined.tasks.map(task=>task.id).sort()).toEqual(["a:build","a:test","b:build","b:test","c:build","c:test"]);
});

test("plans the service queues behind its in-flight limit reuse the read inside the batch; the same targets of another batch or without a batch read again",async()=>{
 const{calls,plan}=setup();
 await Promise.all([plan(["a:test"]),plan(["b:test"])]);
 await plan(["c:test"]);
 expect(calls.slice).toBe(1);
 await plan(["c:test"],{batch:"batch-token-2"});
 expect(calls.slice).toBe(2);
 await plan(["c:test"],{batch:undefined});await plan(["c:test"],{batch:undefined});
 expect(calls.slice).toBe(4);
 await plan(["c:test"],{agent:"other"});
 expect(calls.slice).toBe(5);
});

test("every waiting plan sees the progress of the one read, so none of them looks silent",async()=>{
 const{plan}=setup(),seen:number[]=[0,0,0];
 await Promise.all([0,1,2].map(at=>plan(["a:test"],{progress:()=>{seen[at]!++;}})));
 expect(seen).toEqual([1,1,1]);
});

test("a cancelled plan leaves alone, the last plan to leave stops the read",async()=>{
 const{calls,plan}=setup(),one=new AbortController();
 const first=plan(["a:test"],{signal:one.signal}),second=plan(["b:test"]);
 await pause(5);one.abort(new Error("gone"));
 await expect(first).rejects.toThrow("gone");
 expect((await second).tasks.length).toBeGreaterThan(0);
 expect(calls).toEqual({slice:1,capture:1,aborted:0});
 const left=new AbortController(),right=new AbortController(),both=[plan(["a:test"],{signal:left.signal,batch:"batch-token-9"}),plan(["b:test"],{signal:right.signal,batch:"batch-token-9"})];
 await pause(5);left.abort(new Error("stop"));right.abort(new Error("stop"));
 await Promise.allSettled(both);
 await pause(60);
 expect(calls.aborted).toBe(1);
});

test("a plan that names an unknown target fails alone and the others of the batch finish",async()=>{
 const{plan}=setup();
 const rows=await Promise.allSettled([plan(["a:test"]),plan(["nope:build"]),plan(["b:test"])]);
 expect(rows.map(row=>row.status)).toEqual(["fulfilled","rejected","fulfilled"]);
 expect((rows[1] as PromiseRejectedResult).reason.code).toBe("unknown-target");
});
