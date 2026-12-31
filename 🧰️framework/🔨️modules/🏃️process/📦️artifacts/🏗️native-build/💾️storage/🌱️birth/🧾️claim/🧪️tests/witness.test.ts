import {expect,test} from "bun:test";
import Ajv from "ajv";
import {join} from "node:path";
import {tmpdir} from "node:os";
import {verifyRecoveredNativeCreatorClaimWitnessV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import storage from "../../../🧬️schema/🔣️.json";
import fixture from "./witness.json";
import {validateJsonSchemaSubset} from "../../../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

test("closed recovered witness agrees with Ajv",()=>{
 const ajv=new Ajv({strict:false});ajv.addSchema(storage);ajv.addSchema(schema);const validate=ajv.getSchema(schema.$id+"#/definitions/RecoveredWitness");expect(validate).toBeDefined();
 const cases=[fixture.witness,...fixture.invalid.map(kind=>{const row=structuredClone(fixture.witness) as any;if(kind==="extra")row.extra=true;else if(kind==="digest")row.sidecarSha256="bad";else if(kind==="identity")row.root.ino=4;else if(kind==="request")row.request.allocation="bad";else delete row.parent;return row;})];
 for(const [index,row] of cases.entries()){const expected=index===0;expect(validate!(row)).toBe(expected);expect(validateJsonSchemaSubset((schema.definitions as any).RecoveredWitness,row,schema,[storage]).length===0).toBe(expected);}
});

test("creator retirement verifies the identity envelope before observing filesystem custody", async () => {
 const ajv=new Ajv({strict:false});ajv.addSchema(storage);ajv.addSchema(schema);
 const validate=ajv.getSchema(schema.$id+"#/definitions/RetirementIntentIdentities")!;
 const directory=join(tmpdir(),"semio-creator-retirement-proof"), quarantine=directory+"-quarantine";
 const request={...fixture.witness.request,directory},witness={...fixture.witness,request};
 for(const row of fixture.intents){
  const identities={directory:{...witness.directory},root:{...witness.root}};
  let value:unknown=identities;
  if(row.kind==="root") value={...identities,root:null};
  if(row.kind==="number") value={...identities,directory:{...identities.directory,ino:3}};
  if(row.kind==="unknown") value={...identities,revision:"1"};
  expect(validate(value)).toBe(row.accepted);
  if(!row.accepted){
   const check=()=>{throw Error("Filesystem custody was queried");};
   await expect(verifyRecoveredNativeCreatorClaimWitnessV1(request,witness,quarantine,value as typeof identities,"original",check)).rejects.toThrow("Closed creator retirement identities required");
  }
 }
});
