/** 🏁️ Operation-settle laws: a Vitest suite (fake timers with `advanceTimersByTimeAsync`), owned by the React renderer Vitest config. Run it with `repo test-file`; `bun test` cannot run it. */
import {afterEach,expect,test,vi} from "vitest";
import fixture from "./🔣️.json";
import {createOperationSettleV1,runFollowUpUntilSettledV1} from "../🟦️.ts";
import {backgroundWorkOvertakenV1} from "../background-fault.ts";

afterEach(()=>vi.useRealTimers());
const completion=()=>({instanceId:fixture.instanceId,operation:BigInt(fixture.operation),revision:BigInt(fixture.revision)});

test("ready completion belongs to its exact plugin handle",async()=>{
  const ring=createOperationSettleV1(),a={} as never,b={} as never,row=completion();
  ring.settle(a,row as never);
  const other=ring.wait(b,fixture.instanceId,row.operation);let otherFinished=false;void other.then(()=>{otherFinished=true;});
  await Promise.resolve();expect(otherFinished).toBe(false);
  expect(await ring.wait(a,fixture.instanceId,row.operation)).toBe(row);
  const second=completion();ring.settle(b,second as never);expect(await other).toBe(second);
});

test("waiting operations with identical numeric identities remain independent",async()=>{
  const ring=createOperationSettleV1(),a={} as never,b={} as never,row=completion();
  const first=ring.wait(a,fixture.instanceId,row.operation),second=ring.wait(b,fixture.instanceId,row.operation);let finished=false;void second.then(()=>{finished=true;});
  ring.settle(a,row as never);expect(await first).toBe(row);await Promise.resolve();expect(finished).toBe(false);
  const next=completion();ring.settle(b,next as never);expect(await second).toBe(next);
});

test("limits and watchdog remain global across handles",async()=>{
  vi.useFakeTimers();const ring=createOperationSettleV1(),row=completion(),handles=Array.from({length:fixture.waiterLimit+1},()=>({} as never));
  const waiting=handles.slice(0,-1).map(handle=>ring.wait(handle,fixture.instanceId,row.operation));
  expect(await ring.wait(handles.at(-1)!,fixture.instanceId,row.operation)).toBeNull();
  await vi.advanceTimersByTimeAsync(fixture.watchdogMs);expect(await Promise.all(waiting)).toEqual(Array(fixture.waiterLimit).fill(null));
  const owners=Array.from({length:fixture.ringLimit+1},()=>({} as never));for(const owner of owners)ring.settle(owner,row as never);
  const evicted=ring.wait(owners[0]!,fixture.instanceId,row.operation);await vi.advanceTimersByTimeAsync(fixture.watchdogMs);expect(await evicted).toBeNull();
  expect(await ring.wait(owners[1]!,fixture.instanceId,row.operation)).toBe(row);
});

test("duplicate early completion is consumed only once",async()=>{
  vi.useFakeTimers();const ring=createOperationSettleV1(),handle={} as never,row=completion();
  ring.settle(handle,row as never);ring.settle(handle,row as never);
  expect(await ring.wait(handle,fixture.instanceId,row.operation)).toBe(row);
  const next=ring.wait(handle,fixture.instanceId,row.operation);
  await vi.advanceTimersByTimeAsync(fixture.watchdogMs);
  expect(await next).toBeNull();
});

test("aborting an exact waiter releases its slot for immediate reuse",async()=>{
  const ring=createOperationSettleV1(),handle={} as never,row=completion(),abort=new AbortController();
  const first=ring.wait(handle,fixture.instanceId,row.operation,abort.signal);
  abort.abort();
  const second=ring.wait(handle,fixture.instanceId,row.operation);
  ring.settle(handle,row as never);
  expect(await first).toBeNull();
  expect(await second).toBe(row);
});

test("background work a newer document overtook is no problem, every other fault is",()=>{
  expect(backgroundWorkOvertakenV1("interactive-job.stale")).toBe(true);
  for(const code of ["interactive-job.cancelled","actor.poll.failed","mutation.rejected",""])expect(backgroundWorkOvertakenV1(code),code).toBe(false);
});

for(const law of fixture.followUps)test(`a follow-up action is work until it has settled: ${law.name}`,async()=>{
  let runs=0,open=0;const held:number[]=[];
  await runFollowUpUntilSettledV1(()=>{open+=1;return()=>{open-=1;};},async()=>{runs+=1;held.push(open);return law.codes.length===0?undefined:BigInt(runs);},async operation=>{held.push(open);const code=law.codes[Number(operation)-1];return code===null||code===undefined?{}:{fault:{fault:{code}}};});
  expect({runs,open,held:held.every(count=>count===1)}).toEqual({runs:law.runs,open:0,held:true});
});
