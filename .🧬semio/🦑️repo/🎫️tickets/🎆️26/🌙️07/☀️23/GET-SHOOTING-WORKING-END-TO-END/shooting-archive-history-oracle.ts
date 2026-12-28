import {readFileSync} from "node:fs";
import assert from "node:assert/strict";
import Ajv from "ajv";
const base="✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🕹️play-app";
const law=JSON.parse(readFileSync(base+"/🧪️tests/archive-history.json","utf8"));
const schema={type:"object",additionalProperties:false,required:["version","cases"],properties:{version:{const:1},cases:{type:"array",minItems:8,items:{type:"object",additionalProperties:false,required:["id","kind","urls","expected"],properties:{id:{type:"string"},kind:{enum:["snapshot","create","change","delete"]},urls:{type:"array",minItems:1,items:{type:"string"}},expected:{anyOf:[{type:"array",items:{type:"string"}},{type:"null"}]}}}}}};
assert.equal(new Ajv().validate(schema,law),true);
for(const row of law.cases){
 const roots:string[]=[];const sizes=new Map<string,string>();let invalid=false;
 for(const url of row.kind==="delete"?[]:row.urls){
  if(!url.startsWith("semio-blob:"))continue;
  const line=url.slice(11),match=/^([0-9a-f]{64}):([1-9][0-9]*)b$/.exec(line);
  if(!match||line.length>86||BigInt(match[2])>18446744073709551615n){invalid=true;break}
  assert.equal(Buffer.from(match[1],"hex").length,32);if(sizes.has(match[1])&&sizes.get(match[1])!==match[2]){invalid=true;break}sizes.set(match[1],match[2]);roots.push(line);
 }
 assert.deepEqual(row.expected,invalid?null:[...new Set(roots)].sort(),row.id);
}
const source=readFileSync(base+"/🦀️.rs","utf8");
assert.match(source,/fn snapshot_byte_references\s*\(/);
assert.match(source,/fn mutation_byte_references\s*\(/);
console.log("Ajv and independent typed-history fixture passed");
