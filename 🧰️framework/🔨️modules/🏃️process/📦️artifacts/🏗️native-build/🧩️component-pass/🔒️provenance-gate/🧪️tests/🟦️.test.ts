import {describe,expect,test} from "bun:test";
import schedule from "./schedule.json";
import Ajv from "ajv";
import {CargoProvenanceGateV1} from "../🟦️.ts";

describe("provenance custody",()=>{
 test("neutral custody schedule",async()=>{
  const gate=new CargoProvenanceGateV1(),signal=new AbortController().signal,granted:string[]=[],held=new Map<string,()=>void>();
  for(const action of schedule.actions){
   if("acquire" in action && action.acquire){void gate.acquire(action.phase as "producer"|"observation",signal).then(release=>{held.set(action.acquire!,release);granted.push(action.acquire!);});}
   else if("release" in action && action.release){await Promise.resolve();const release=held.get(action.release);expect(release).toBeDefined();release!();}
   await Promise.resolve();
  }
  expect(granted).toEqual(schedule.granted);
  expect(new Ajv().validate({type:"array",minItems:schedule.granted.length,maxItems:schedule.granted.length,items:schedule.granted.map(value=>({const:value}))},granted)).toBe(true);
 });
 test("concurrent producers finish before observation and queued producers wait",async()=>{
  const gate=new CargoProvenanceGateV1(),signal=new AbortController().signal,events:string[]=[];
  const p1=await gate.acquire("producer",signal),p2=await gate.acquire("producer",signal);
  const observation=gate.acquire("observation",signal).then(release=>{events.push("observation");return release;});
  const producer=gate.acquire("producer",signal).then(release=>{events.push("producer");return release;});
  await Promise.resolve();expect(events).toEqual([]);p1();await Promise.resolve();expect(events).toEqual([]);p2();
  const release=await observation;expect(events).toEqual(["observation"]);release();const next=await producer;expect(events).toEqual(["observation","producer"]);next();
 });
 test("canceled waiter cannot block the next phase",async()=>{
  const gate=new CargoProvenanceGateV1(),live=new AbortController(),cancel=new AbortController();
  const producer=await gate.acquire("producer",live.signal),waiting=gate.acquire("observation",cancel.signal);
  const next=gate.acquire("producer",live.signal);cancel.abort();await expect(waiting).rejects.toBeDefined();producer();(await next)();
 });
 test("already canceled acquisition refuses",async()=>{
  const gate=new CargoProvenanceGateV1(),cancel=new AbortController();cancel.abort();await expect(gate.acquire("producer",cancel.signal)).rejects.toBeDefined();
 });
});
