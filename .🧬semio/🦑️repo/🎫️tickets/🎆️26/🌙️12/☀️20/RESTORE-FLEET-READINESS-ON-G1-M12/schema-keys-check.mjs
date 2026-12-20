import {readFileSync} from "node:fs";
import {resolve,join} from "node:path";
import {pathToFileURL} from "node:url";
import assert from "node:assert/strict";
import ts from "typescript";
import Ajv from "ajv";
const dir=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧾️store-receipt/🧪️tests"),fixture=JSON.parse(readFileSync(join(dir,"schema-keys.json"))),cases=JSON.parse(readFileSync(join(dir,"entry-schema.json"))),schema=JSON.parse(readFileSync(join(dir,"../🧬️schema/🔣️.json"))),validator=await import(pathToFileURL(resolve("🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts")));
for(const path of fixture.schemas){const source=ts.parseJsonText(path,readFileSync(resolve(dir,path),"utf8")),duplicates=[];const visit=node=>{if(ts.isObjectLiteralExpression(node)){const names=new Set();for(const member of node.properties){if(!ts.isPropertyAssignment(member))continue;const name=member.name.getText(source);if(names.has(name))duplicates.push(name);names.add(name)}}ts.forEachChild(node,visit)};visit(source);assert.deepEqual(duplicates,[],path)}
const validate=new Ajv({strict:false}).compile({$ref:"#/definitions/Entry",definitions:schema.definitions});for(const row of cases){assert.equal(validate(row.entry),row.valid,row.name);assert.equal(validator.validateJsonSchemaSubset(schema.definitions.Entry,row.entry,schema).length===0,row.valid,row.name)}
console.log("TypeScript duplicate-key parser: "+fixture.schemas.length+" schemas; Ajv and repository validator: "+cases.length+" cases");
