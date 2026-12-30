import { createHash } from "node:crypto";
import { spawnSync } from "node:child_process";
import assert from "node:assert/strict";
import { test } from "node:test";
import { workerSource } from "./root-worker-fixture.mjs";
const texts={v1:"verified release one",v2:"verified release two"};
const hashes=Object.fromEntries(Object.entries(texts).map(([v,s])=>[v,createHash("sha256").update(s).digest("hex")]));
test("fixture variants parse as modules and retain both generations",()=>{
 for(const version of ["v1","v2"]){const source=workerSource(version,hashes),r=spawnSync(process.execPath,["--input-type=module","--check"],{input:source,encoding:"utf8"});assert.equal(r.status,0,r.stderr);for(const hash of Object.values(hashes))assert.ok(source.includes(hash));assert.ok(source.includes("/_semio/plugin-modules/smoke"));assert.ok(source.includes("event.clientId"));}
 assert.notEqual(workerSource("v1",hashes),workerSource("v2",hashes));
});
test("fixture digests agree with Python",()=>{
 const code="import sys,json,hashlib\nx=json.load(sys.stdin)\nprint(json.dumps({k:hashlib.sha256(v.encode()).hexdigest() for k,v in x.items()}))";
 const r=spawnSync("python3",["-c",code],{input:JSON.stringify(texts),encoding:"utf8"});assert.equal(r.status,0,r.stderr);assert.deepEqual(JSON.parse(r.stdout),hashes);
});
