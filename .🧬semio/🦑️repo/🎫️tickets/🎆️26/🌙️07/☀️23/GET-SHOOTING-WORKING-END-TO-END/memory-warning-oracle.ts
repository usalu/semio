import {readFileSync,existsSync} from "node:fs";
import assert from "node:assert/strict";
import Ajv from "ajv";
const dir="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/🧪️tests/🧮️memory-warning";
const law=JSON.parse(readFileSync(dir+"/🔣️.json","utf8"));
const integer={type:"integer",minimum:0};
const schema={type:"object",additionalProperties:false,required:["version","cases"],properties:{version:{const:1},cases:{type:"array",minItems:6,items:{type:"object",additionalProperties:false,required:["id","bytes","witnessed","ceiling","reported","percent","grant","threshold","expected"],properties:{id:{type:"string"},bytes:integer,witnessed:integer,ceiling:integer,reported:{type:"boolean"},percent:integer,grant:integer,threshold:integer,expected:{anyOf:[{type:"string"},{type:"null"}]}}}}}};
assert.equal(new Ajv().validate(schema,law),true);
for(const c of law.cases){
 const predicates=[c.bytes>c.witnessed,c.bytes>=c.ceiling,!c.reported];
 const expected=predicates.every(Boolean)?"guest linear memory at "+c.bytes+" B — "+c.percent+"% of the "+c.grant+" B budget (~"+Math.floor(c.bytes/1048576)+" MiB of ~"+Math.floor(c.grant/1048576)+" MiB), at or above the "+c.threshold+"% lifetime warning threshold":null;
 assert.equal(c.expected,expected,c.id);
}
assert(existsSync(dir+"/🦀️.rs"),"referenced Rust warning test must exist");
console.log("Ajv and independent six-case warning oracle passed");
