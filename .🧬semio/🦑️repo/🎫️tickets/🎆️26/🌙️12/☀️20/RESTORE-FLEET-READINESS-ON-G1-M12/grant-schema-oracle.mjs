import {readFileSync} from "node:fs";
import {pathToFileURL} from "node:url";
import {resolve} from "node:path";
import assert from "node:assert/strict";
import Ajv from "ajv";
const base="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/",rows=JSON.parse(readFileSync(base+"🧪️tests/🪪️footprint/grant-schema.json","utf8")),files=[base+"🧬️schema/🔣️.json",base+"🧬️schema/🗜️runtime/🔣️.json"];
const {validateJsonSchemaSubset}=await import(pathToFileURL(resolve("🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts")).href);
for(const file of files){const schema=JSON.parse(readFileSync(file,"utf8")),ajv=new Ajv({strict:false,allowUnionTypes:true}).compile({definitions:schema.definitions,$ref:"#/definitions/Grant"});
 for(const row of rows){const grant={id:"footprint-grant1",operation:"command",jobs:1,cpu:1,reservedMegabytes:1024,admittedAtMs:1000,observedMegabytes:row.observed,pid:1,startMs:10,bootAtMs:1,...row.unknown===null?{}:{footprintUnknown:row.unknown}};
 const external=!!ajv(grant),actual=validateJsonSchemaSubset(schema.definitions.Grant,grant,schema).length===0;
 assert.equal(external,row.valid,file+" "+row.name+" Ajv");assert.equal(actual,external,file+" "+row.name+" native");}}
console.log("authored and embedded grant schemas agree with Ajv on "+rows.length+" cases");
