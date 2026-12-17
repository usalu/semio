/** 🔏️ The admission protocol is what the selected scheduler manifest declares, never the schema file as it stands on disk. */
import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import Ajv from "ajv";
import {ADMISSION_PROTOCOL_DIGEST_V1,admissionProtocolDigestV1,admissionProtocolOfManifestV1,requireAdmissionProtocolAtManifestV1} from "../🟦️.ts";
import {schedulerCargoSelectionV1} from "../../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};
import vectorSchema from "./🧬️.json" with {type:"json"};
import headroom from "./🔭️headroom.json" with {type:"json"};
import admissionSchema from "../../🧬️schema/🔣️.json" with {type:"json"};

test("the protocol vectors satisfy their schema",()=>{expect(new Ajv().validate(vectorSchema,vectors)).toBe(true);});

test("the growth-only advice changes exactly the headroom wire definition",()=>{
  expect(ADMISSION_PROTOCOL_DIGEST_V1).toBe(headroom.currentDigest);
  const withoutGrowth=structuredClone(admissionSchema);
  expect(headroom.definition).toBe("HeadroomV1");
  expect(Object.hasOwn(withoutGrowth.definitions.HeadroomV1.properties,headroom.addedProperty)).toBe(true);
  expect(Object.hasOwn(withoutGrowth.definitions.HeadroomV1,headroom.addedConstraint)).toBe(true);
  Reflect.deleteProperty(withoutGrowth.definitions.HeadroomV1.properties,headroom.addedProperty);
  Reflect.deleteProperty(withoutGrowth.definitions.HeadroomV1,headroom.addedConstraint);
  expect(admissionProtocolDigestV1(withoutGrowth)).toBe(headroom.withoutGrowthDigest);
  const accepts=new Ajv().compile(admissionSchema.definitions.HeadroomV1),reply={v:1,op:"headroom",wait:true,growthRequired:true,predictedBytes:1};
  expect(accepts(reply)).toBe(true);
  expect(accepts({...reply,wait:false})).toBe(false);
  expect(accepts({...reply,fleetOnly:true})).toBe(false);
  expect(accepts({...reply,growthRequired:false})).toBe(false);
});

for(const row of vectors.digests)test(`protocol digest matches the independent oracle: ${row.name}`,()=>{
  expect(admissionProtocolDigestV1(row.document)).toBe(row.digest);
  expect(row.digest===vectors.digests[0]!.digest).toBe(row.sameAsBase);
});

for(const row of vectors.manifests)test(`manifest check: ${row.name}`,()=>{
  const read=()=>{if(row.manifest===null)throw Error("gone");return row.manifest;},run=()=>requireAdmissionProtocolAtManifestV1("/m/Cargo.toml",read,vectors.running);
  if(row.outcome==="ok")expect(run).not.toThrow();
  if(row.outcome==="differs")expect(run).toThrow("running-broker-protocol-differs-from-selected-compiler");
  if(row.outcome==="undeclared")expect(run).toThrow("selected-scheduler-manifest-declares-no-admission-protoc");
  if(row.outcome==="unavailable")expect(run).toThrow("unavailable");
});

test("the selected scheduler manifest declares the protocol of the code that is running",()=>{
  const {manifest}=schedulerCargoSelectionV1();
  expect(admissionProtocolOfManifestV1(readFileSync(manifest,"utf8"))).toBe(ADMISSION_PROTOCOL_DIGEST_V1);
  expect(()=>requireAdmissionProtocolAtManifestV1(manifest)).not.toThrow();
});

test("only the selected manifest is read, so edits of the schema file on disk cannot fail a running process",()=>{
  const {manifest}=schedulerCargoSelectionV1(),reads:string[]=[];
  requireAdmissionProtocolAtManifestV1(manifest,path=>{reads.push(path);return readFileSync(path,"utf8");});
  expect(reads).toEqual([manifest]);
});
