/** 🪦️ Contract: a test run that was ended from outside (a warden cancel, a kill by the host or a peer: its output carries the death note of a child ended with SIGKILL, SIGTERM, SIGINT or SIGHUP) is an unverified outcome of the host, never a red the stage caused and never a pass, on the overlay and on the live baseline alike; the gate retries it without a restage. A crash by another signal and a plain failing test stay what they are. A language-agnostic table and an independent Python model give the same verdicts as the rule.
 * @see ../../🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {LAND_BASELINE_POLICY_V1,landBaselineKilledV1,landBaselineSplitV1,landBaselineV1,type LandBaselinePortV1} from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";
import fixture from "./🔣️.json";

const here=import.meta.dir,python=testPythonV1(),ajv=new Ajv({strict:false,allowUnionTypes:true});
const WARDEN=fixture.cases[2]!.detail,UNATTRIBUTED=fixture.cases[0]!.detail,UNATTRIBUTED_DE=fixture.cases[1]!.detail,PLAIN=fixture.cases[8]!.detail;
const passes:LandBaselinePortV1=async request=>request.files.map(file=>({file,status:"passed" as const,names:[],cached:false}));

test("the killed table satisfies the closed schema and the rule and the independent Python model agree",()=>{
 const check=ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/KilledCase"});
 for(const row of fixture.cases)expect(check(row),row.name).toBe(true);
 expect(check({...fixture.cases[0],killed:"yes"})).toBe(false);
 expect(LAND_BASELINE_POLICY_V1.externalSignals).toEqual(["SIGKILL","SIGTERM","SIGINT","SIGHUP"]);
 expect(fixture.cases.map(row=>landBaselineKilledV1(row.detail)!==undefined)).toEqual(fixture.cases.map(row=>row.killed));
 expect(landBaselineKilledV1(UNATTRIBUTED)).toBe("SIGKILL");expect(landBaselineKilledV1(fixture.cases[3]!.detail)).toBe("SIGTERM");
 expect(python,"python3 is required for the independent model").toBeTruthy();
 const run=spawnSync(python!,["-I",join(here,"🐍️.py")],{input:JSON.stringify(fixture),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(JSON.parse(run.stdout)).toEqual({killed:fixture.cases.map(row=>row.killed)});
});

test("a red whose own run was ended from outside is unverified and retried, never refused as caused by the stage, in both languages",async()=>{
 for(const language of ["en","de"] as const){
  const killed=await landBaselineSplitV1({failures:[{file:fixture.file,names:["harness runs a file"],detail:language==="en"?UNATTRIBUTED:UNATTRIBUTED_DE}],port:passes,language});
  expect(killed.refused,language).toEqual([]);expect(killed.unverified.map(row=>row.file),language).toEqual([fixture.file]);
  expect(killed.suffix.get(fixture.file),language).toContain(language==="en"?"retry later without restaging":"später ohne neues Stagen erneut versuchen");
  expect(killed.suffix.get(fixture.file),language).toContain(language==="en"?"ended from outside with SIGKILL":"von außen mit SIGKILL beendet");
 }
 const warden=await landBaselineSplitV1({failures:[{file:fixture.file,names:[],detail:WARDEN}],port:passes,language:"en"});
 expect(warden.refused).toEqual([]);expect(warden.unverified).toHaveLength(1);
 const plain=await landBaselineSplitV1({failures:[{file:fixture.file,names:["harness runs a file"],detail:PLAIN}],port:passes,language:"en"});
 expect(plain.refused.map(row=>row.file),"the same red without a death note is the stage's").toEqual([fixture.file]);expect(plain.unverified).toEqual([]);
});

test("a live baseline run that was ended from outside gives no verdict on the live tree, so the stage's red is never counted against it",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-killed-")),saved=process.env.SEMIO_MACHINE_STATE_DIRECTORY;delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;
 try{
  let asked=0;
  mkdirSync(dirname(join(directory,fixture.file)),{recursive:true});writeFileSync(join(directory,fixture.file),"export {};\n");
  const port=landBaselineV1({root:directory,now:()=>1_800_000_000_000,tests:async request=>{asked++;return {passed:false,lines:[],failures:request.files.map(file=>({file,names:[],detail:UNATTRIBUTED}))};}});
  const rows=await port({files:[fixture.file],language:"en"});
  expect(rows.map(row=>row.status)).toEqual(["unverified"]);expect(rows[0]!.reason).toContain("ended from outside with SIGKILL");expect(asked,"measured once more within the budget").toBe(1+LAND_BASELINE_POLICY_V1.unverifiedRetries);
  const split=await landBaselineSplitV1({failures:[{file:fixture.file,names:["harness runs a file"],detail:PLAIN}],port,language:"en"});
  expect(split.refused,"an unverified baseline never refuses").toEqual([]);expect(split.unverified).toHaveLength(1);
 }finally{if(saved!==undefined)process.env.SEMIO_MACHINE_STATE_DIRECTORY=saved;rmSync(directory,{recursive:true,force:true});}
});
