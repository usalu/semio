import {strict as assert} from "node:assert";
import fc from "fast-check";
import {createHeldProgressFilter} from "./cargo-preparation-progress-filter";
const mod=await import(process.cwd()+"/🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts");
const control='[script] {"owner":"x"}';
const accept=(line:string)=>line===control;
for(const chunks of [["count 1\r","count 2\r"],["[scr","ipt] {","x}\n"],[control.slice(0,7),control.slice(7)+"\n","next"],["[script] x","tail"]]){
 const f=createHeldProgressFilter(accept,4096);const output=chunks.map(x=>f.push(x)).join("")+f.finish();const expected=chunks.join("").split("\n").filter((row,i,a)=>i===a.length-1||!accept(row.replace(/\r$/u,""))).join("\n");assert.equal(output,expected);
}
const f=createHeldProgressFilter(accept,4096);assert.equal(f.push("count 1\r"),"count 1\r");
fc.assert(fc.property(fc.array(fc.constantFrom("abc", "[script] ", "x\n", control+"\n", "\r"),{maxLength:40}), parts=>{
 const input=parts.join("");const r=createHeldProgressFilter(accept,8192);const actual=parts.map(p=>r.push(p)).join("")+r.finish();const expected=input.split("\n").map((row,i,rows)=>i===rows.length-1?accept(row.replace(/\r$/u,""))?"":row:accept(row.replace(/\r$/u,""))?"":row+"\n").join("");return actual===expected;
}),{numRuns:500});
assert.equal(typeof mod.admissionWaitEdgeOfLineV1,"function");
console.log("held prefix filter: 500 chunking cases passed");

const real="[script] {\"owner\":\"semio:admission\",\"command\":\"admission-wait\",\"stage\":\"running\",\"admissionWait\":\"open\"}";
assert.equal(mod.admissionWaitEdgeOfLineV1(real),"open");
const r=createHeldProgressFilter(line=>mod.admissionWaitEdgeOfLineV1(line)!==undefined,4096);
assert.equal(r.push("loading\r"),"loading\r");
assert.equal(r.push("\n"),"\n");
assert.equal(r.push(real.slice(0,8)),"");
assert.equal(r.push(real.slice(8)+"\nnext"),"next");
assert.equal(r.finish(),"");
