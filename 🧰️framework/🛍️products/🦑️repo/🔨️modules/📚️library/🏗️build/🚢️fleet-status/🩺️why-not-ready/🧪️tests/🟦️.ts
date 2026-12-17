/** 🩺️ Contract: the first blocker of a worker is read from its records in a fixed order and said in English and German; the TypeScript reading equals an independent Python model on the shared cases, and the reader of a real store directory finds the same blocker.
 * @see ../🔣️.json @see ../🧪️cases.json */
import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import schema from "../🔣️.json" with {type:"json"};
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import cases from "../🧪️cases.json" with {type:"json"};
import {fleetBlockerV1,fleetWhyNotReadyV1,type FleetBlockerEvidenceV1} from "../🟦️.ts";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const here=(name:string)=>fileURLToPath(new URL(name,import.meta.url));

test("the blocker equals an independent Python model on every shared case, in both languages",()=>{
 const run=spawnSync(testPythonV1()??"python3",["-I",here("../🐍️.py"),here("../🔣️.json"),here("../🧪️cases.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout) as {kind:string;en:string;de:string}[];
 cases.cases.forEach((row,index)=>{
  const evidence=row.evidence as FleetBlockerEvidenceV1,want=expected[index]!;
  const {kind,en,de}=fleetBlockerV1(evidence);
  expect(kind,row.name).toBe(row.kind);
  expect({kind,en,de},row.name).toEqual(want);
  expect(want,row.name).toEqual(row.expected);
 });
 expect(new Set(cases.cases.map(row=>row.kind)).size).toBe(9);
});

test("a store directory is read into the same verdict, one worker or all, and a short name resolves",()=>{
 const store=mkdtempSync(join(tmpdir(),"why-not-ready-"));roots.push(store);
 const origin=(name:string,files:Record<string,unknown>)=>{const folder=join(store,"v1","origins",name);mkdirSync(folder,{recursive:true});for(const [file,value] of Object.entries(files))writeFileSync(join(folder,file),JSON.stringify(value));};
 const record=(over:object)=>({version:1,ready:false,stage:"repo-mcp",stageIndex:2,stageCount:5,refusal:null,reason:{code:"previous-failed"},fault:null,lastFailure:{stage:"repo-mcp",code:"source-transient",fault:"boom"},consentBlocked:null,...over});
 origin("g1-m12",{"ready.json":record({}),"fleet-auth.json":{version:1}});
 origin("g1-m04",{"ready.json":record({ready:true,stage:null,stageIndex:5,lastFailure:null}),"fleet-auth.json":{version:1}});
 origin("g1-m07",{"fleet-auth.json":{version:1},"retired.json":{retired:true}});
 const all=fleetWhyNotReadyV1({storeRoot:store,nowMs:1000,language:"en"});
 expect(all.map(row=>[row.origin,row.kind])).toEqual([["g1-m04","ready"],["g1-m07","retired"],["g1-m12","stage"]]);
 expect(all.find(row=>row.origin==="g1-m12")!.text).toBe("g1-m12: working in stage repo-mcp 2/5: boom");
 const one=fleetWhyNotReadyV1({storeRoot:store,nowMs:1000,language:"de",worker:"m12"});
 expect(one).toHaveLength(1);expect(one[0]!.text).toBe("g1-m12: arbeitet in Stufe repo-mcp 2/5: boom");
 expect(fleetWhyNotReadyV1({storeRoot:store,nowMs:1000,language:"en",worker:"m99"})).toEqual([]);
});

test("the command prints every worker in the language asked for, both when none is resolvable, and its exit code says whether all are ready",async()=>{
 const {runFleetWhyNotReadyCliV1}=await import("../⌨️command/🟦️.ts");
 const store=mkdtempSync(join(tmpdir(),"why-not-ready-cli-"));roots.push(store);
 const folder=join(store,"v1","origins","g1-m03");mkdirSync(folder,{recursive:true});writeFileSync(join(folder,"fleet-auth.json"),"{}");
 const run=async(args:string[],environment:Record<string,string>)=>{const lines:string[]=[];const code=await runFleetWhyNotReadyCliV1("/nowhere",args,environment,line=>lines.push(line),{storeRoot:store,nowMs:1});return{code,lines};};
 expect(await run(["m03"],{SEMIO_LANGUAGE:"de"})).toEqual({code:1,lines:["g1-m03: hat noch keinen Bereitschaftseintrag veröffentlicht."]});
 expect(await run([],{})).toEqual({code:1,lines:["g1-m03: has published no readiness record yet.","g1-m03: hat noch keinen Bereitschaftseintrag veröffentlicht."]});
 expect((await run(["m99"],{SEMIO_LANGUAGE:"en"})).code).toBe(2);
 const validate=new Ajv({strict:true}).compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Report"});
 for(const [args,code,want] of [[["m03","--json"],1,cases.reports.blocked],[["m99","--json"],2,cases.reports.unknown]] as const){
  const result=await run([...args],{SEMIO_LANGUAGE:"de"});
  expect(result.code).toBe(code);
  expect(result.lines).toHaveLength(1);
  const report:unknown=JSON.parse(result.lines[0]!);
  expect(validate(report),JSON.stringify(validate.errors)).toBe(true);
  expect(report).toEqual(want);
 }
});
