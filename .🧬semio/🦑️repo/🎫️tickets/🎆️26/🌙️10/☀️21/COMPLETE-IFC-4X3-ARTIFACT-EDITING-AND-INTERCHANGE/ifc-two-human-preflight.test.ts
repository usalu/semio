import { expect,test } from "bun:test";
import Ajv from "ajv";
import schema from "./ifc-two-human-preflight.schema.json";
import { candidateReadinessV1, guardIfcWitnessV1 } from "./ifc-two-human-preflight";
const absent={stdioHead:"missing",bimHead:"missing",stdioChannel:"mismatch",bimChannel:"mismatch",stdioPair:"missing",bimPair:"missing",run:"pending",grant:"pending"} as const;

test("each edition fails closed with distinct source, grant, actor and mount reasons",()=>{
 for(const edition of ["2x3","4","4x3"] as const){
  const report=candidateReadinessV1(edition,absent);
  expect(new Ajv().validate(schema,report)).toBe(true);
  for(const reason of ["stdio-model-missing","stdio-bim-model-missing","stdio-channel-mismatch","stdio-bim-channel-mismatch","stdio-descriptor-pair-missing","stdio-bim-descriptor-pair-missing","actor-a-session-unbound","actor-b-session-unbound","mounted-target-unbound","checkpoint-owner-unbound"]) expect(report.reasons).toContain(reason);
  expect(report.ready).toBe(false);
 }
});

test("matching data or a completed run cannot impersonate held authority",async()=>{
 const report=candidateReadinessV1("4x3",{stdioHead:"present-unverified",bimHead:"present-unverified",stdioChannel:"present-unverified",bimChannel:"present-unverified",stdioPair:"present-unverified",bimPair:"present-unverified",run:"finished-unverified",grant:"present-unverified"});
 expect(report.ready).toBe(false);
 expect(report.reasons).toContain("component-attestation-unbound");
 expect(report.reasons).toContain("actor-a-session-unbound");
 let calls=0;
 const witness=guardIfcWitnessV1({id:"neutral-fixture",async observe(){calls++;return {a:{},b:{}};}},report);
 await expect(witness.observe("initial",{} as never)).rejects.toThrow("actor-a-session-unbound");
 expect(calls).toBe(0);
});

test("cancellation precedes any witness work",async()=>{
 const report=candidateReadinessV1("4",absent),controller=new AbortController();controller.abort(Error("cancelled"));
 const witness=guardIfcWitnessV1({id:"neutral-fixture",async observe(){throw Error("must not run");}},report);
 await expect(witness.observe("initial",{signal:controller.signal} as never)).rejects.toThrow("cancelled");
});

test("real checkpoint witness candidate remains blocked before either neutral owner is read",async()=>{
 const {actorCheckpointWitnessProposalV1}=await import("./ifc-actor-checkpoint-observation");
 let calls=0;
 const owner=(actor:"a"|"b")=>({actor,async capture(){calls++;throw Error("must not capture");},async readPair(){calls++;throw Error("must not fetch");}});
 const witness=guardIfcWitnessV1(actorCheckpointWitnessProposalV1(owner("a"),owner("b")),candidateReadinessV1("4x3",absent));
 await expect(witness.observe("initial",{signal:new AbortController().signal} as never)).rejects.toThrow("checkpoint-owner-unbound");
 expect(calls).toBe(0);
});

test("forged ready data cannot turn a fixture into live authority",async()=>{
 let called=false;
 const witness=guardIfcWitnessV1({id:"neutral-fixture",async observe(){called=true;return {a:{},b:{}};}},{ready:true,reasons:[]} as never);
 await expect(witness.observe("initial",{signal:new AbortController().signal} as never)).rejects.toThrow("runtime-authority-bridge-unbound");
 expect(called).toBe(false);
});
