import {test,expect} from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import {readFileSync} from "node:fs";
import {encodeBackboneWorkerRequest,decodeBackboneWorkerRequest} from "@semio-tech/framework/backbone";
import {ActorPublicationReceiptsV1} from "../publication-receipts.ts";
import {ActorMutationBarrierV1} from "../../🛑️mutation-barrier/🟦️.ts";
import fixture from "./publication-receipt.json";
const receipt=(status:"applied"|"unavailable")=>({kind:"browser-actor-publication-receipt" as const,...fixture.owner,status});
test("exact publication receipt roundtrips and rejects foreign fields and statuses",()=>{
 for(const status of fixture.statuses){const row=receipt(status as any);expect(decodeBackboneWorkerRequest(encodeBackboneWorkerRequest(row as any))).toEqual(row);}
 for(const bad of [{...receipt("applied"),status:"unknown"},{...receipt("applied"),clientInstanceId:"invalid"},{...receipt("applied"),extra:1}])expect(()=>decodeBackboneWorkerRequest(encodeBackboneWorkerRequest(bad as any))).toThrow();
});
test("exact client and actor result must be posted and applied before releasing the hold",async()=>{
 const barrier=new ActorMutationBarrierV1(8),root=barrier.admit()!,child=root.hold(),registry=new ActorPublicationReceiptsV1(8),actor={};expect(registry.begin(actor,fixture.owner,fixture.owner.clientInstanceId,child)).toBe(true);root.finish(true);const pause=barrier.pause()!,wait=pause.wait(new AbortController().signal);let ready=false;void wait.then(v=>{ready=v});
 expect(registry.receive({},receipt("applied"))).toBe(false);expect(registry.receive(actor,{...receipt("applied"),clientInstanceId:fixture.foreignClient})).toBe(false);expect(registry.receive(actor,{...receipt("applied"),actionSequence:5})).toBe(false);expect(registry.receive(actor,receipt("applied"))).toBe(true);await Promise.resolve();expect(ready).toBe(false);registry.posted(actor,fixture.owner,fixture.owner.clientInstanceId);expect(await wait).toBe(true);expect(registry.receive(actor,receipt("applied"))).toBe(false);pause.release();
});
test("unavailable, capacity exhaustion, and retirement cannot claim ready",async()=>{
 for(const reason of ["unavailable","capacity","retirement"]){const barrier=new ActorMutationBarrierV1(8),root=barrier.admit()!,child=root.hold(),registry=new ActorPublicationReceiptsV1(1),actor={};expect(registry.begin(actor,fixture.owner,fixture.owner.clientInstanceId,child)).toBe(true);if(reason==="capacity")expect(registry.begin(actor,{...fixture.owner,actionSequence:5},fixture.owner.clientInstanceId,root.hold())).toBe(false);if(reason==="retirement")registry.close();if(reason==="unavailable"){registry.posted(actor,fixture.owner,fixture.owner.clientInstanceId);expect(registry.receive(actor,receipt("unavailable"))).toBe(true);}root.finish(true);const pause=barrier.pause()!;expect(await pause.wait(new AbortController().signal)).toBe(false);pause.release();registry.close();}
});

test("opt-in action survives worker roundtrip and nontrue flags are refused",()=>{
 const action={kind:"browser-actor-action",...fixture.owner,payload:{kind:"ui-intent",bytes:[1]},publicationReceipt:true};
 expect(decodeBackboneWorkerRequest(encodeBackboneWorkerRequest(action as any))).toEqual(action);
 expect(()=>decodeBackboneWorkerRequest(encodeBackboneWorkerRequest({...action,publicationReceipt:false} as any))).toThrow("browserActorAction.publicationReceipt: invalid");
 const ordinary={...action} as any;delete ordinary.publicationReceipt;expect(decodeBackboneWorkerRequest(encodeBackboneWorkerRequest(ordinary))).toEqual(ordinary);
});

test("independent AJV schema agrees on receipt fixtures and refusals",()=>{
 const schema=JSON.parse(readFileSync("🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/📤️publication/🧬️publication-receipt.schema.json","utf8"));const validate=new Ajv2020().compile(schema);
 for(const status of fixture.statuses)expect(validate(receipt(status as any))).toBe(true);
 for(const bad of [{...receipt("applied"),status:"unknown"},{...receipt("applied"),clientInstanceId:"invalid"},{...receipt("applied"),extra:1}])expect(validate(bad)).toBe(false);
});

test("a missing publication receipt expires without blocking later admissions or claiming drain", async () => {
  const timers = new Map<number, () => void>();
  let time = 0;
  let nextTimer = 0;
  const advance = (value: number) => {
    time = value;
    for (const [id, callback] of [...timers]) {
      timers.delete(id);
      callback();
    }
  };
  const registry = new ActorPublicationReceiptsV1(1, {
    now: () => time,
    after: (callback, _duration) => {
      const id = ++nextTimer;
      timers.set(id, callback);
      return () => { timers.delete(id); };
    },
  });
  const actor = {};
  const barrier = new ActorMutationBarrierV1(2);
  expect(registry.begin(actor, fixture.owner, fixture.owner.clientInstanceId, barrier.admit()!)).toBe(true);
  registry.posted(actor, fixture.owner, fixture.owner.clientInstanceId);
  advance(fixture.expiry.before);
  expect(registry.receive({}, receipt("applied"))).toBe(false);
  expect(timers.size).toBe(1);
  advance(fixture.expiry.deadline);
  expect(registry.receive(actor, receipt("applied"))).toBe(false);
  expect(timers.size).toBe(0);
  const next = { ...fixture.owner, actionSequence: fixture.expiry.nextSequence };
  expect(registry.begin(actor, next, next.clientInstanceId, barrier.admit()!)).toBe(true);
  registry.posted(actor, next, next.clientInstanceId);
  expect(registry.receive(actor, { ...receipt("applied"), actionSequence: next.actionSequence })).toBe(true);
  expect(timers.size).toBe(0);
  const pause = barrier.pause()!;
  expect(await pause.wait(new AbortController().signal)).toBe(false);
  pause.release();
  registry.close();
});
