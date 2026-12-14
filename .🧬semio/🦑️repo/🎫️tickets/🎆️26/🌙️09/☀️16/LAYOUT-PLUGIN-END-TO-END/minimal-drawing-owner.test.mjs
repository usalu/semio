import assert from "node:assert/strict";
import { DatabaseSync } from "node:sqlite";
import { readFileSync } from "node:fs";
const root="✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/";
const f=JSON.parse(readFileSync(root+"🚪️io/💾️binary/📸️snapshot/🧪️tests/🔬️unit/minimal-genesis.fixture.json","utf8"));
const db=new DatabaseSync(":memory:");const q=db.prepare("SELECT length(?) > 0 AND ?>0 AND ?>0 AS valid");assert.equal(q.get(f.id,f.width,f.height).valid,1);assert.equal(q.get("",f.width,f.height).valid,0);assert.equal(q.get(f.id,0,f.height).valid,0);
const s=readFileSync(root+"🧬️schema/📸️snapshot/🌱️minimal/🦀️.rs","utf8");
for(const x of ["pub fn birth_demand", "pub fn admit", "pub fn take_demand", "pub fn next_work_demand", "reserve_one_funded", "LocalMemberGenesisProducer"])assert.ok(s.includes(x),x);
console.log("SQLite fixture and paid owner source checks passed");
