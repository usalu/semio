/** 🩹️ Contract: a worker whose stage keeps failing but that has a verified installed `repo` publishes ready with a typed `degraded` record and withholds only the capabilities that need the failed stage; the readiness equals an independent Python model on the shared vectors, the record satisfies the schema of `ready.json`, and a withheld capability is never admitted.
 * @see ../🟦️.ts @see ../🧪️vectors.json */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "../🧪️vectors.json" with {type:"json"};
import {READY_DEGRADED_POLICY_V1,readyCapabilityAdmittedV1,readyDegradedV1,readyPublicationV1,readyWithheldOfV1,type ReadyDegradedInputV1} from "../🟦️.ts";
import {READY_STAGES_V1} from "../../🟦️.ts";

const here=(name:string)=>fileURLToPath(new URL(name,import.meta.url));
const model=()=>{const run=spawnSync("python3",["-I",here("../🐍️.py"),here("../../🧬️schema/🔣️.json"),here("../🧪️vectors.json")],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout) as {publication:unknown[];admission:boolean[]};};

test("the published readiness equals the vectors and an independent Python model",()=>{
 const expected=model();
 vectors.publication.forEach((row,index)=>{
  const got=readyPublicationV1(row.input as ReadyDegradedInputV1),{en:_en,de:_de,...record}=got.degraded??{en:"",de:""} as Record<string,unknown>;
  const flat={ready:got.ready,degraded:got.degraded===null?null:record,next:got.next};
  expect(flat,row.name).toEqual(row.expected);
  expect({ready:got.ready,degraded:got.degraded,next:got.next},row.name).toEqual(expected.publication[index] as never);
 });
});

test("admission refuses exactly the withheld capabilities and equals the Python model",()=>{
 const expected=model().admission;
 vectors.admission.forEach((row,index)=>{
  expect(readyCapabilityAdmittedV1(row.withheld,row.capability),row.name).toBe(row.admitted);
  expect(row.admitted,row.name).toBe(expected[index]!);
 });
 expect(readyCapabilityAdmittedV1(null,"cargo")).toBe(true);
});

test("a degraded record is bilingual, names the withheld capabilities and validates against the schema of ready.json",()=>{
 const ajv=new Ajv({strict:false}),validate=ajv.compile({definitions:schema.definitions,$ref:"#/definitions/Degraded"});
 let seen=0;
 for(const row of vectors.publication){
  const got=readyPublicationV1(row.input as ReadyDegradedInputV1);
  if(got.degraded===null)continue;
  seen++;
  expect(validate(got.degraded),JSON.stringify(validate.errors)).toBe(true);
  expect(got.degraded.en).toContain(got.degraded.capabilitiesWithheld.join(", "));
  expect(got.degraded.de).toContain(got.degraded.capabilitiesWithheld.join(", "));
  expect(got.degraded.en).not.toBe(got.degraded.de);
  expect(readyWithheldOfV1({degraded:got.degraded})).toEqual(got.degraded.capabilitiesWithheld);
 }
 expect(seen).toBeGreaterThanOrEqual(6);
 const bare=readyPublicationV1(vectors.publication.find(row=>row.name.startsWith("held native without installed packages"))!.input as ReadyDegradedInputV1).degraded!;
 expect(bare.en).toContain("Missing: the installed packages of the checkout");expect(bare.de).toContain("Es fehlt: die installierten Pakete des Arbeitsbaums");
 expect(readyWithheldOfV1(null)).toEqual([]);expect(readyWithheldOfV1({degraded:{capabilitiesWithheld:["x","cargo"]}})).toEqual(["cargo"]);
});

test("law: every stage of the plan has a row, only declared capabilities are withheld and a stage never skips an earlier one",()=>{
 const names=READY_STAGES_V1.map(stage=>stage.name),rows=READY_DEGRADED_POLICY_V1.stages as Record<string,{skips:string[];withholds:string[]}>;
 expect(Object.keys(rows)).toEqual(names);
 const needs=Object.keys(READY_DEGRADED_POLICY_V1.needs),requires=READY_DEGRADED_POLICY_V1.requires as Record<string,string[]>;
 expect(Object.keys(requires).sort()).toEqual([...READY_DEGRADED_POLICY_V1.capabilities].sort());
 for(const list of Object.values(requires)){expect(list.length).toBeGreaterThan(0);for(const need of list)expect(needs).toContain(need);}
 for(const [name,row] of Object.entries(rows)){
  for(const capability of row.withholds)expect(READY_DEGRADED_POLICY_V1.capabilities).toContain(capability);
  for(const skipped of row.skips)expect(names.indexOf(skipped)).toBeGreaterThan(names.indexOf(name));
  expect(row.withholds.some(capability=>["doctor","leases","cache"].includes(capability)),name).toBe(false);
 }
});

test("a verified repo is required and below the attempts threshold nothing degrades",()=>{
 const input:Omit<ReadyDegradedInputV1,"attempts"|"repoVerified">={stages:vectors.stages.map(name=>({name,current:name!=="native"})),failure:{stage:"native",code:"stage-failed",nextAttemptMs:5},now:1};
 expect(readyDegradedV1({...input,attempts:READY_DEGRADED_POLICY_V1.attemptsBeforeDegraded,repoVerified:true})).not.toBeNull();
 expect(readyDegradedV1({...input,attempts:READY_DEGRADED_POLICY_V1.attemptsBeforeDegraded-1,repoVerified:true})).toBeNull();
 expect(readyDegradedV1({...input,attempts:9,repoVerified:false})).toBeNull();
});
