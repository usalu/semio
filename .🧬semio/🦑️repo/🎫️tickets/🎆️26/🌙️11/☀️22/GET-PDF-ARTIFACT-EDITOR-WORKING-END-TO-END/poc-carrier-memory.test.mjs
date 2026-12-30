import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { createRequire } from "node:module";
import { DatabaseSync } from "node:sqlite";
import { fileURLToPath } from "node:url";
import { test } from "node:test";
const require=createRequire(import.meta.url);
const Ajv=require("ajv/dist/2020");
const fixture=JSON.parse(readFileSync(new URL("./poc-carrier-memory.cases.json",import.meta.url)));
const schema=JSON.parse(readFileSync(new URL("./poc-carrier-memory.schema.json",import.meta.url)));
const path=fileURLToPath(new URL("./wait-release-memory.cjs",import.meta.url));
const run=(x, mode="--plan-poc-carrier")=>spawnSync(process.execPath,[path,"probe-release","probe-site",mode,String(x)],{encoding:"utf8"});
test("carrier probe selection agrees with independent SQL oracle",()=>{
 assert.equal(new Ajv({strict:true}).validate(schema,fixture),true);
 const db=new DatabaseSync(":memory:"); db.exec("create table choices(value integer primary key)");
 for(const c of fixture.choicesMiB)db.prepare("insert into choices values (?)").run(c);
 const query=db.prepare("select max(value) as value from choices where value <= ?");
 for(const {reachableMiB,carriedMiB} of fixture.cases){const r=run(reachableMiB);assert.equal(r.status,0,r.stderr);assert.deepEqual(JSON.parse(r.stdout),{carriedMiB});assert.equal(query.get(reachableMiB).value,carriedMiB);const lean=run(reachableMiB,"--plan-poc-carrier");assert.equal(lean.status,0,lean.stderr);assert.deepEqual(JSON.parse(lean.stdout),{carriedMiB})}
 for(const invalid of ["-1","x","1.5","99999999999999999"])assert.notEqual(run(invalid).status,0);db.close();
});
