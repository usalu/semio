import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { createRequire } from "node:module";
import { DatabaseSync } from "node:sqlite";
import { fileURLToPath } from "node:url";
import { test } from "node:test";
const require=createRequire(import.meta.url);
const Ajv=require("ajv/dist/2020");
const fixture=JSON.parse(readFileSync(new URL("./poc-release-memory.cases.json",import.meta.url)));
const schema=JSON.parse(readFileSync(new URL("./poc-release-memory.schema.json",import.meta.url)));
const path=fileURLToPath(new URL("./wait-release-memory.cjs",import.meta.url));
const run=(x, mode="--plan-poc")=>spawnSync(process.execPath,[path,"probe-release","probe-site",mode,String(x)],{encoding:"utf8"});
test("schema-first selection agrees with independent SQL oracle",()=>{
 assert.equal(new Ajv({strict:true}).validate(schema,fixture),true);
 const db=new DatabaseSync(":memory:"); db.exec("create table choices(value integer primary key)");
 for(const c of fixture.choicesMiB)db.prepare("insert into choices values (?)").run(c);
 const query=db.prepare("select max(value) as value from choices where value <= ?");
 for(const {reachableMiB,carriedMiB} of fixture.cases){const r=run(reachableMiB);assert.equal(r.status,0,r.stderr);assert.deepEqual(JSON.parse(r.stdout),{carriedMiB});assert.equal(query.get(reachableMiB).value,carriedMiB);const lean=run(reachableMiB,"--plan-poc-lean");assert.equal(lean.status,0,lean.stderr);assert.deepEqual(JSON.parse(lean.stdout),{carriedMiB})}
 for(const invalid of ["-1","x","1.5","99999999999999999"])assert.notEqual(run(invalid).status,0);db.close();
});

test("lean parent cap keeps an admission retry within its selected size", () => {
 const env={...process.env,PDF_RELEASE_PARENT_CAP:"1792"};
 const invoke=(reachable,mode="--plan-poc-lean",settings=env)=>spawnSync(process.execPath,[path,"probe-release","probe-site",mode,String(reachable)],{encoding:"utf8",env:settings});
 const db = new DatabaseSync(":memory:");
 db.exec("CREATE TABLE grants (value INTEGER PRIMARY KEY)");
 for (const grant of fixture.choicesMiB) db.prepare("INSERT INTO grants VALUES (?)").run(grant);
 const expected = db.prepare("SELECT max(value) AS allowed FROM grants WHERE value <= min(?, ?)");
 for (const [reachable, carriedMiB] of [[1791, null], [1792, 1792], [2560, 1792], [4096, 1792]]) {
   const result = invoke(reachable);
   assert.equal(result.status, 0, result.stderr);
   assert.deepEqual(JSON.parse(result.stdout), {carriedMiB});
   assert.equal(expected.get(reachable, 1792).allowed, carriedMiB);
 }
 db.close();
 for(const cap of ["1793","-1","bad"]) assert.notEqual(invoke(4096,"--plan-poc-lean",{...env,PDF_RELEASE_PARENT_CAP:cap}).status,0);
 assert.notEqual(invoke(4096,"--plan-poc-carrier").status,0);
});
