import assert from "node:assert/strict";
import {resolve} from "node:path";
import {readFile} from "node:fs/promises";
const {prepareExport}=await import(resolve("inspection.ts"));
const {decode,formats}=await import(resolve("exchange.ts"));
const {invitations}=await import(resolve("model.ts"));
const {document}=JSON.parse(await readFile(resolve("🧪️tests/cases.json")));
const expected={...document,tax:0,items:document.items.map(row=>({...row,price:0}))};
const profiles=["tendering","csv","xlsx","layout","pdf","sia","x83","onormRequest"];
for(const de of [true,false]){
 let count=0;
 async function exchange(bill,format){
   const {data}=await prepareExport(bill,format,de,false,undefined,false,undefined,true);
   const [restored,actual]=await decode(typeof data==="string"?new TextEncoder().encode(data):data,"test."+formats[format][1]);
   assert.equal(actual,format);
   assert.ok(invitations.has(restored),format);
   assert.deepEqual(restored,expected,format);
   return restored;
 }
 for(const source of profiles){
   const first=await exchange(document,source);
   for(const target of profiles){
     try{await exchange(first,target)}
     catch(e){console.error(source,target);throw e}
     count++;
   }
 }
 console.log(de?"DE":"EN",count,"two-stage invitation exchanges passed");
}
