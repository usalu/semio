import {expect,test} from "bun:test";
import {resolve,join} from "node:path";
import Ajv from "ajv";
import {requireReceivedNxPoolV1} from "../../📥️inputs/🔐️received-pool.ts";
import poolFixture from "./🔣️pool.json" with {type:"json"};
import poolSchema from "./🔣️pool.schema.json" with {type:"json"};
import {nxGraphReceivedStoreRootV1} from "../../🟦️.ts";

/** 🏠️ A snapshot lane issues the received Nx graph store for the live machine root its graph consumers pass, whichever admitted root the Nx process names. */
test("received Nx graph store root is the machine root of a snapshot caller",()=>{
 const snapshot=resolve("/tmp/semio-snapshot-lane/source-1"),live=resolve("/tmp/semio-live-root"),caller={workspaceRoot:snapshot,originalRoot:live};
 expect(nxGraphReceivedStoreRootV1(live,caller)).toBe(live);
 expect(nxGraphReceivedStoreRootV1(snapshot,caller)).toBe(live);
 expect(()=>nxGraphReceivedStoreRootV1(resolve("/tmp/semio-other-root"),caller)).toThrow("Original declared Nx workspace required");
 expect(nxGraphReceivedStoreRootV1(live,{workspaceRoot:live})).toBe(live);
});

/** 🛑️ A received graph refuses lost or substituted parent custody before it can request an exclusive birth. */
test("received Nx pool requires its exact present parent without recreating it",()=>{
 const oracle=new Ajv({strict:true}).compile(poolSchema);expect(oracle(poolFixture)).toBe(true);
 const expected=resolve(import.meta.dir,"expected-root"),missing=join(import.meta.dir,".missing-received-pool-"+crypto.randomUUID());
 for(const row of poolFixture.cases){
  const path=row.kind==="directory"?import.meta.dir:row.kind==="file"?import.meta.path:missing;
  const invoke=()=>requireReceivedNxPoolV1(path,expected,row.bound?expected:expected+"-foreign");
  if(row.accepted)expect(invoke,row.id).not.toThrow();else expect(invoke,row.id).toThrow();
 }
 expect(()=>requireReceivedNxPoolV1(missing,expected,expected)).toThrow("retire the original invocation and its descendants");
});
