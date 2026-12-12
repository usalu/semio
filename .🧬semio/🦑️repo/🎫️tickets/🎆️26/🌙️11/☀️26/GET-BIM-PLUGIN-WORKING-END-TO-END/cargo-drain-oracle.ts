import Ajv from "ajv/dist/2020";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {createHash} from "node:crypto";
import assert from "node:assert/strict";
import schema from "./cargo-failure-custody-schema.json" with {type:"json"};
import fixture from "./cargo-drain-fixture.json" with {type:"json"};
const directory=process.argv[2],validator=new Ajv({strict:false}).compile(schema),run=JSON.parse(readFileSync(join(directory,"run.json"),"utf8"));assert.equal(run.state,"finished");
const records=[0,1,2].map(i=>{const bytes=readFileSync(join(directory,`cargo-failure-${i}.json`));const row=JSON.parse(bytes.toString());assert.ok(validator(row),JSON.stringify(validator.errors));return {row,sha256:createHash("sha256").update(bytes).digest("hex")};});
for(const {row} of records){if(row.owner==="nested"){assert.equal(row.exitCode,19);assert.equal(row.records[0].message,"nested error");continue;}const expected=fixture.cases.find(item=>item.id===row.owner)!;assert.equal(expected.expected,"saved");assert.equal(row.exitCode,expected.code);assert.equal(row.signal,expected.signal);assert.equal(row.malformed,1);assert.equal(row.records[0].message,"structured error");assert.ok(row.stderr.some((line:string)=>line.includes("undefined symbol")));}
assert.deepEqual(records.map(x=>x.row.owner).sort(),["cancel","failure","nested"]);console.log(JSON.stringify({validated:records.map(x=>({owner:x.row.owner,sha256:x.sha256}))}));
