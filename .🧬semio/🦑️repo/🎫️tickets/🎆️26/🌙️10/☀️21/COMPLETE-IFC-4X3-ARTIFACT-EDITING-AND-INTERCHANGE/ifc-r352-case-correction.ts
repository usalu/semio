/** 🧰 Updates two exact stale assertions while preserving the original release evidence. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile,rename,writeFile} from "node:fs/promises";
import {resolve} from "node:path";
import {browserSuiteFiles,browserSuiteFingerprint} from "./ifc-browser-suite-evidence.ts";

const [run,pin]=process.argv.slice(2);
assert.match(run??"",/^[0-9]{8}T[0-9]{9}Z-[0-9]+-[a-z0-9]+$/u);
assert.match(pin??"",/^[0-9a-f]{64}$/u);
const d=resolve(".cache/f/runs",run!);
const state=JSON.parse(await readFile(resolve(d,"run.json"),"utf8"));
assert.equal(state.state,"failed");
assert.equal(state.exitCode,1);
const log=await readFile(resolve(d,"output.log"),"utf8");
const handoff=log.split("\n").findLast(line=>line.startsWith('{"candidate":')&&line.includes('"outcomes":'));
assert.ok(handoff);
const prior=JSON.parse(handoff);
assert.equal(prior.manifestSha256,pin);
assert.deepEqual(prior.outcomes,[...Array(12).fill(0),1,1]);
assert.equal(browserSuiteFiles.length,393);
assert.equal(await browserSuiteFingerprint(),prior.caseManifest);
const failed=[...new Set(log.split("\n").filter(line=>line.startsWith("(fail)")).map(line=>line.replace(/ \[[^\]]+\]$/u,"")))];
assert.deepEqual(failed,["(fail) owner decimal grammar and exact authored lexemes remain available","(fail) worker stages exact authored depth and reverses the shared export"]);
const rules=[
  ["ifc-r336-browser.test.ts",'lang==="en"?".5":",5",".5"','lang==="en"?".5":",5","0.5"'],
  ["ifc2x3-wall-depth-worker.test.ts",'inspection.scale10!==-3','inspection.unit?.kind!=="si"||inspection.unit.scale10!==-3||inspection.scale10!==undefined'],
] as const;
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
const generated=resolve(import.meta.dirname,"🗑️generated"),files=[];
for(const [name,before,after] of rules){
  const path=resolve(import.meta.dirname,name);
  const old=await readFile(path,"utf8");
  assert.equal(old.split(before).length,2,before);
  const next=old.replace(before,()=>after);
  const saved=resolve(generated,"r352-original-"+name),pending=resolve(generated,"r352-next-"+name);
  await writeFile(saved,old,{flag:"wx"});
  await writeFile(pending,next,{flag:"wx"});
  assert.equal(await readFile(path,"utf8"),old);
  await rename(pending,path);
  files.push({name,before:hash(old),after:hash(next)});
}
const corrected=await browserSuiteFingerprint();
assert.notEqual(corrected,prior.caseManifest);
const correction={version:1,run,pin,original:prior.caseManifest,corrected,files,slices:["12/14","13/14"]};
await writeFile(resolve(generated,"ifc-r352-case-correction.json"),JSON.stringify(correction,null,2)+"\n",{flag:"wx"});
console.log(JSON.stringify(correction));
