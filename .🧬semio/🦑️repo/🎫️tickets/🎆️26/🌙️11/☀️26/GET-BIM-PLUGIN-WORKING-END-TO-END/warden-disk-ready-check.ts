import {readFileSync} from "node:fs";import {resolve} from "node:path";import assert from "node:assert/strict";
const fixture=JSON.parse(readFileSync(resolve(import.meta.dir,"warden-disk-ready-fixture.json"),"utf8")),oracle=JSON.parse(readFileSync(resolve(import.meta.dir,"🗑️generated/warden-disk-ready-oracle.json"),"utf8"));
const gate=(r:Record<string,unknown>)=>["identity","seal","policy","disk_factory","disk_facts","disk_tick","disk_schema","digest","exclusive_gate"].every(k=>r[k]===true)?"ready":"reject";
for(const row of fixture.cases){assert.equal(gate(row),row.expected,row.id);assert.equal(gate(row),oracle[row.id],row.id);}console.log(JSON.stringify({scenarios:fixture.cases.length,oracle:"sqlite",scope:"preflight model only"}));
