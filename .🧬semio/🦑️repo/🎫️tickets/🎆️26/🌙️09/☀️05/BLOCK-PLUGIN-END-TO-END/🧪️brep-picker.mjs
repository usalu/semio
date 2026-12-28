import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import Ajv from "ajv";
const read=n=>JSON.parse(readFileSync(new URL(n,import.meta.url),"utf8"));
const f=read("🧫️brep-picker.json");assert.ok(new Ajv().validate(read("🧬️brep-picker.schema.json"),f));
for(const row of f.cases)assert.equal(Object.keys(f.loan).every(key=>row.loan[key]===f.loan[key]),row.accepted,row.id);
assert.equal(f.accepted,".sbrep");console.log("Ajv/independent identity oracle: same owner accepted and foreign document/generation refused");
