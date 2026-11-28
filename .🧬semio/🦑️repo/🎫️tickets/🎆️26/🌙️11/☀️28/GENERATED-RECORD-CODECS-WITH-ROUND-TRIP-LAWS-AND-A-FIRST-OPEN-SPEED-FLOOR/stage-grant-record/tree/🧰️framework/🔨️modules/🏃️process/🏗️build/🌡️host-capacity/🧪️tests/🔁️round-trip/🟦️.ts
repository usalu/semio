/** 🔁️ Contract: the grant record is generated from its one declaration `GrantRecord` and the generated writer and reader agree: the checked-in codec is what the declaration generates, the versioned definitions match the declared fingerprint, save → load → equal holds for every sample (part rewrites, removal, foreign isolation, coverage of every field), Ajv accepts every file the writer leaves, and a grant the real gate holds reads back current through the codec. Runs in about a second, instead of a browser or fleet loop finding a save/load mismatch.
 * @see ./🧫️fixtures/🔣️.json
 * @see ../../💾️grant-record/🤖️generated/🟦️.ts
 * @see ../../../../../🧬️schema/💾️persistence/🧪️testing/⚖️round-trip/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {setTimeout as sleep} from "node:timers/promises";
import Ajv from "ajv";
import {requireFreshPersistedRecordCodecV1} from "../../../../../🧬️schema/💾️persistence/🏭️generate/🟦️.ts";
import {persistedRecordFingerprintV1,requirePersistedRecordDeclarationV1,type PersistedRecordSchemaV1} from "../../../../../🧬️schema/💾️persistence/🟦️.ts";
import {persistedRecordRoundTripLawV1} from "../../../../../🧬️schema/💾️persistence/🧪️testing/⚖️round-trip/🟦️.ts";
import {grantRecordPathsV1,grantRecordV1,readGrantRecordV1,removeGrantRecordV1,writeGrantRecordRowV1,writeGrantRecordStatsV1,writeGrantRecordV1,type GrantRecordPartsV1} from "../../💾️grant-record/🤖️generated/🟦️.ts";
import {grantRecordPortsV1,prepare} from "../../🎫️gate/📖️status/🟦️.ts";
import {newHostCapacityIdV1,readHostCapacityPolicyV1,withHostCapacityV1,type HostSampleV1} from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";
import decisionFixture from "../🧫️fixtures/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";

const roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(tmpdir(),"hcr-"));roots.push(root);return prepare(root);};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const schemaFile=fileURLToPath(new URL("../../🧬️schema/🔣️.json",import.meta.url)),codecFile=fileURLToPath(new URL("../../💾️grant-record/🤖️generated/🟦️.ts",import.meta.url));
const declaration=requirePersistedRecordDeclarationV1(schema as unknown as PersistedRecordSchemaV1,"GrantRecord"),samples=fixture.samples as unknown as {name:string;key:string;parts:GrantRecordPartsV1}[];
const ajv=new Ajv({allErrors:true,strict:false,validateFormats:false}),third=(definition:string)=>ajv.compile({definitions:schema.definitions,$ref:`#/definitions/${definition}`});

test("the checked-in codec is exactly what the declaration GrantRecord generates",()=>{
 expect(()=>requireFreshPersistedRecordCodecV1(schemaFile,"GrantRecord",codecFile)).not.toThrow();
});

test("the versioned definitions of the grant record match its declared fingerprint (a change raises format.version)",()=>{
 const fingerprint=persistedRecordFingerprintV1(schema as unknown as PersistedRecordSchemaV1,declaration);
 expect(declaration.format.fingerprint,`Grant, Handover, Phase or GrantFormat changed: raise GrantRecord format.version and record the fingerprint ${fingerprint}`).toBe(fingerprint);
 expect<string>(grantRecordV1.fingerprint).toBe(fingerprint);
});

test("save → load → equal holds for every grant sample, with part rewrites, removal, foreign isolation and full coverage",()=>{
 expect(persistedRecordRoundTripLawV1({schema:schema as unknown as PersistedRecordSchemaV1,declaration,codec:{paths:grantRecordPathsV1,write:writeGrantRecordV1,writePart:{row:writeGrantRecordRowV1,stats:writeGrantRecordStatsV1},read:readGrantRecordV1,remove:removeGrantRecordV1},ports:grantRecordPortsV1,directory:fresh(),samples})).toEqual([]);
});

test("Ajv accepts every file the generated writer leaves as its declared definition",()=>{
 const directory=fresh();
 for(const sample of samples){
  writeGrantRecordV1(grantRecordPortsV1,directory,sample.key,sample.parts);
  const paths=grantRecordPathsV1(directory,sample.key);
  for(const part of declaration.parts){
   if(part.name==="stats"&&sample.parts.stats===undefined)continue;
   const validate=third(part.definition),value=JSON.parse(readFileSync(paths[part.name as keyof typeof paths],"utf8"));
   expect(validate(value),`${sample.name} ${part.name}: ${JSON.stringify(validate.errors)}`).toBe(true);
  }
 }
});

test("a grant the real gate holds reads back current through the generated reader, with its measurements",async()=>{
 const policy=readHostCapacityPolicyV1({...decisionFixture.policy,wait:{...decisionFixture.policy.wait,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0,lockStaleMilliseconds:2000,staleMilliseconds:60000}});
 const host:HostSampleV1={version:1,atMs:0,platform:"darwin",cores:10,totalMegabytes:32768,availableMegabytes:20000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:10};
 const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined},directory=fresh();
 await withHostCapacityV1({directory,policy,control,environment:{LANG:"en_US.UTF-8"},write:()=>undefined,sample:async()=>({host:{...host,atMs:Date.now()},swappedOutMegabytes:0}),request:{id:newHostCapacityIdV1(),operation:"run",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:2000,perJobMegabytes:0,cpuPerJob:1}},async handle=>{
  await sleep(policy.wait.heartbeatMilliseconds*8);
  const record=readGrantRecordV1(grantRecordPortsV1,directory,handle.id);
  expect(record.kind).toBe("current");
  if(record.kind==="current"){expect(record.parts.row.id).toBe(handle.id);expect(record.parts.stats?.observations??0).toBeGreaterThan(0);}
 });
 expect(readGrantRecordV1(grantRecordPortsV1,directory,"absentgrant1").kind).toBe("foreign");
});
