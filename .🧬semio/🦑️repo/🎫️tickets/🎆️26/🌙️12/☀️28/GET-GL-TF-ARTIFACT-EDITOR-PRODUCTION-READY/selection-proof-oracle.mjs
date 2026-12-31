// 🧪️ Independent selection-rule replay for source/revision, primary and placeholder vectors.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";

const schema = { type: "object", required: ["cases"], properties: { cases: { type: "array", minItems: 1, items: {
  type: "object", required: ["name","source","issuerSource","revision","issuerRevision","format","required","buffers","claimedPrimary","claimedPlaceholders","result"],
  properties: { name:{type:"string"}, source:{type:"string"}, issuerSource:{type:"string"}, revision:{type:"string"}, issuerRevision:{type:"string"}, format:{enum:["json","glb"]}, required:{type:"boolean"}, buffers:{type:"array",items:{type:"object",required:["declared","uri","fallback","bytes"],properties:{declared:{type:"integer",minimum:0},uri:{type:["string","null"]},fallback:{type:"boolean"},bytes:{anyOf:[{type:"null"},{type:"array",items:{type:"integer",minimum:0,maximum:255}}]}}}}, claimedPrimary:{type:["integer","null"]}, claimedPlaceholders:{type:"array",items:{type:"boolean"}}, result:{type:"string"}, bin:{type:["integer","null"]} }
} } } };
const data=JSON.parse(await readFile(new URL("./selection-proof-fixture.json",import.meta.url),"utf8"));
const validate=new Ajv({strict:false}).compile(schema);
assert(validate(data), JSON.stringify(validate.errors));
function replay(c) {
  if(c.source!==c.issuerSource || c.revision!==c.issuerRevision) return {result:"source-mismatch"};
  const placeholders=c.buffers.map(b=>c.required && Array.isArray(b.bytes) && b.bytes.length===0 && b.uri===null && b.fallback);
  let primary=null;
  if(c.format==="glb" && placeholders[0]) {
    const index=c.buffers.findIndex((b,i)=>i>0 && Array.isArray(b.bytes) && b.bytes.length>0);
    if(index<0) return {result:"missing-primary"};
    primary=index;
  }
  if(c.claimedPrimary!==primary) return {result:"primary-mismatch"};
  if(placeholders.length!==c.claimedPlaceholders.length || placeholders.some((x,i)=>x!==c.claimedPlaceholders[i])) return {result:"placeholder-mismatch"};
  if(c.buffers.some((b,i)=>(b.bytes===null || b.bytes.length<b.declared) && !placeholders[i])) return {result:"missing-resource"};
  let bin=null;
  if(c.format==="glb" && c.buffers.length) {
    const index=primary??0, b=c.buffers[index];
    if(b.bytes!==null && (b.bytes.length>0 || b.uri===null)) bin=index;
  }
  return {result:"accept",bin};
}
for(const c of data.cases) {
  const got=replay(c); assert.equal(got.result,c.result,c.name);
  if(got.result==="accept") assert.equal(got.bin,c.bin,c.name);
}
console.log(`${data.cases.length} source-issued selection vectors match independent Ajv replay.`);
