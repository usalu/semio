/** 🧾️ Compares the exact fleet test verdict with Ajv and the retained selection law. */
import assert from "node:assert/strict";
import {spawnSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {pathToFileURL} from "node:url";
const [binary,fixture,contract,ajv]=process.argv.slice(2);
const schema=JSON.parse(readFileSync(contract,"utf8"));
const {default:Ajv}=await import(pathToFileURL(ajv).href);
const valid=new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/Result"});
const receipt=(paths,result)=>{
 if(!valid(result)||result.status!=="passed")return false;
 const requested=new Set(paths),received=new Set(result.files.map(file=>file.file));
 const identities=new Set(result.files.map(file=>JSON.stringify([file.file,file.mode,file.table,file.suite])));
 const counts=Object.fromEntries(["passed","failed","skipped","not-run"].map((status,index)=>[
  index===3?"notRun":status,result.files.filter(file=>file.status===status).length,
 ]));
 return requested.size>0&&received.size===requested.size&&[...requested].every(path=>received.has(path))
  &&identities.size===result.files.length&&Object.keys(counts).every(key=>counts[key]===result.counts[key])
  &&result.files.every(file=>file.status==="passed"&&!file.unverified?.length);
};
const run=(input)=>spawnSync(binary,["--verify-fleet-test-receipt-v1"],
 {input:JSON.stringify(input),encoding:"utf8",timeout:10000});
const cases=JSON.parse(readFileSync(fixture,"utf8"));
for(const {id,requested,result,verified} of cases){
 assert.equal(receipt(requested,result),verified,id);
 const child=run({version:1,schema,requested,result});
 assert.equal(child.status,0,child.stderr||String(child.signal));
 assert.deepEqual(JSON.parse(child.stdout),{version:1,verified},id);
}
const {requested,result}=cases[0];
for(const input of [{version:1,schema:{...schema,title:"Wrong checkout law"},requested,result},{version:1,schema,requested,result,foreign:true}]){
 const child=run(input);assert.equal(child.status,2,child.stderr);assert.equal(child.stdout,"");
}
console.log(JSON.stringify({verifiedCases:cases.length,refusedFrames:2}));
