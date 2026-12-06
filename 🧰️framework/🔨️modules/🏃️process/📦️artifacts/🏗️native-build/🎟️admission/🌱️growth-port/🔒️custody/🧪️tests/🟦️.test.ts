import {expect, test} from "bun:test";
import {retainCompilerGrowthV1} from "../🟦️.ts";

test("growth stop enters compiler cancellation before allowing supplemental EOF", async()=>{
 const events:string[]=[],worker=new AbortController(),reason=Error("Native preemption");
 let reaped!:()=>void;
 const settling=new Promise<void>(resolve=>{reaped=resolve;});
 const lease=retainCompilerGrowthV1({revoked:worker.signal,release:()=>events.push("eof")},actual=>{
  expect(actual).toBe(reason);
  events.push("cancel compiler");
  return settling;
 });
 worker.abort(reason);
 expect(events).toEqual(["cancel compiler"]);
 lease.release();
 lease.release();
 expect(events).toEqual(["cancel compiler"]);
 events.push("compiler reaped");
 reaped();
 await settling;
 expect(events).toEqual(["cancel compiler","compiler reaped","eof"]);
});

test("broker transport loss also preserves the reservation through compiler settlement",async()=>{
 const events:string[]=[],worker=new AbortController();
 let settled!:()=>void;
 const terminal=new Promise<void>(resolve=>{settled=resolve;});
 const lease=retainCompilerGrowthV1({revoked:worker.signal,release:()=>events.push("release")},()=>{
  events.push("cancel");
  return terminal;
 });
 lease.revoke?.(Error("broker gone"));
 lease.release();
 expect(events).toEqual(["cancel"]);
 settled();
 await terminal;
 expect(events).toEqual(["cancel","release"]);
});

test("ordinary release-only scopes keep their established lifecycle",()=>{
 let count=0;
 const legacy=retainCompilerGrowthV1({release:()=>count++},undefined);
 expect(legacy.revoke).toBeUndefined();
 legacy.release();
 expect(count).toBe(1);
 const controller=new AbortController();
 expect(()=>retainCompilerGrowthV1({revoked:controller.signal,release:()=>count++},undefined)).toThrow();
 expect(count).toBe(2);
});
