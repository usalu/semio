/** 🔏️ The admission protocol is what the selected scheduler manifest declares, never the schema file as it stands on disk. */
import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import Ajv from "ajv";
import {ADMISSION_PROTOCOL_DIGEST_V1,admissionProtocolDigestV1,admissionProtocolOfManifestV1,requireAdmissionProtocolAtManifestV1} from "../🟦️.ts";
import {schedulerCargoSelectionV1} from "../../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};
import vectorSchema from "./🧬️.json" with {type:"json"};

test("the protocol vectors satisfy their schema",()=>{expect(new Ajv().validate(vectorSchema,vectors)).toBe(true);});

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
