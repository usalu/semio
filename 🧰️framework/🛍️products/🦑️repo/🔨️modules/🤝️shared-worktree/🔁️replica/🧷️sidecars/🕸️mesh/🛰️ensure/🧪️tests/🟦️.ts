import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {meshEnsureDecisionV1,meshEnsureGateVersionV1,meshEnsurePickV1,meshEnsureLaunchV1} from "../🟨️.mjs";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import launch from "./launch.json" with {type:"json"};
import launchSchema from "./launch.schema.json" with {type:"json"};
import {meshNoticeV1,meshPolicyV1,meshSchemaV1} from "../../🟨️.mjs";
import {validateJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

const here=import.meta.dir,fixture=JSON.parse(readFileSync(join(here,"..","..","🧪️tests","🧫️fixtures","🛰️ensure.json"),"utf8"));

test("worker launch vectors agree with SQLite",()=>{
 expect(new Ajv({strict:true}).validate(launchSchema,launch)).toBe(true);
 const db=new Database(":memory:");
 try{const sql=db.query("SELECT NOT ?1 AND ?2 AND NOT ?3 AS allowed");for(const row of launch){expect(meshEnsureLaunchV1(row.off,row.machine,row.busy)).toBe(row.launch);expect(Boolean((sql.get(Number(row.off),Number(row.machine),Number(row.busy)) as {allowed:number}).allowed)).toBe(row.launch);}}finally{db.close();}
});

test("the ensure fixture is valid against the mesh schema",()=>{
 expect(validateJsonSchemaSubset(meshSchemaV1.definitions.EnsureFixture,fixture,meshSchemaV1)).toEqual([]);
});

test("the gate version of a program text is read, 0 without one",()=>{
 for(const row of fixture.gateVersion)expect(meshEnsureGateVersionV1(row.text,meshPolicyV1)).toBe(row.expected);
 expect(meshEnsureGateVersionV1(readFileSync(join(here,"..","..","🟨️.mjs"),"utf8"),meshPolicyV1)).toBe(meshPolicyV1.gateVersion);
});

test("every decision case gets its verdict",()=>{
 for(const row of fixture.decision)expect(meshEnsureDecisionV1(row.facts,meshPolicyV1),row.name).toBe(row.expected);
});

test("the source snapshot is the newest one whose mesh files all match their sealed hashes",()=>{
 for(const row of fixture.pick)expect(meshEnsurePickV1(row.candidates,meshPolicyV1),row.name).toBe(row.expected);
});

test("every ensure notice exists in English and German with its parameters filled in",()=>{
 const values={origin:"g1-m11",digest:"4272cd457002",runtime:"/bin/bun",log:"ensure.log",store:"/store",minutes:"10",candidates:"bun, node",error:"spawn failed"};
 for(const key of ["mesh.ensure-started","mesh.ensure-no-source","mesh.ensure-no-runtime","mesh.ensure-failed"]){
  const notice=meshNoticeV1(key,values);
  expect(notice.en).toContain("g1-m11");expect(notice.de).toContain("g1-m11");expect(notice.en).not.toMatch(/\{[a-z]+\}/u);expect(notice.de).not.toMatch(/\{[a-z]+\}/u);expect(notice.en).not.toBe(notice.de);
 }
});

test("the python oracle plays the same fixture without a mismatch",()=>{
 const run=spawnSync("python3",["-I",join(here,"🐍️.py")],{encoding:"utf8"});
 expect(run.stdout).toMatch(/^[1-9][0-9]* checks, 0 mismatches\n$/);
 expect(run.status).toBe(0);
});
