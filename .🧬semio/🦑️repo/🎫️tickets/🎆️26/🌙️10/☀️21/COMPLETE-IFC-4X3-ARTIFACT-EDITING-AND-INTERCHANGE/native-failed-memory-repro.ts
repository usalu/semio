/** 🧪️ Reproduces an in-memory risk hint and the existing owner frontend decision. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {createRequire} from "node:module";
import {pathToFileURL} from "node:url";

const require=createRequire(import.meta.url);
const lodash=require("lodash") as {max(values:number[]):number|undefined};
const corpus=JSON.parse(readFileSync(new URL("./native-failed-memory-cases.json",import.meta.url),"utf8"));
const owner=await import(pathToFileURL(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️threads/🟦️.ts")).href);
assert.equal(owner.unitThreadsVerdictV1({args:["--crate-name","a","--out-dir","o","-Z","threads=0"],budgetMegabytes:corpus.budgetMegabytes,host:{level:"calm",availableMegabytes:8000,guardMegabytes:1638}}),undefined);
type Sample={crate:string;profile:string;started:boolean;status:number;signal:string|null;cause:string;peakBytes:number;threads:number};
const valid=(s:Sample,crate:string,profile:string)=>s.crate===crate&&s.profile===profile&&s.started===true&&s.cause==="unknown"&&((s.signal==="SIGTERM"&&s.status===143)||(s.signal==="SIGKILL"&&s.status===137))&&Number.isSafeInteger(s.peakBytes)&&s.peakBytes>0&&Number.isSafeInteger(s.threads)&&s.threads>=0&&s.threads<=64;
const reduce=(samples:Sample[],crate:string,profile:string)=>samples.reduce<number|null>((a,s)=>valid(s,crate,profile)?Math.max(a??0,Math.ceil(s.peakBytes/1048576)):a,null);
const rows=corpus.cases.map((row:{name:string;samples:Sample[];risk:number|null;threads:number|null})=>{
  const risk=reduce(row.samples,corpus.crate,corpus.profile);
  const oracle=lodash.max(row.samples.filter(s=>valid(s,corpus.crate,corpus.profile)).map(s=>Math.ceil(s.peakBytes/1048576)))??null;
  const verdict=owner.unitThreadsVerdictV1({args:["--crate-name","a","--out-dir","o","-Z","threads=0"],budgetMegabytes:corpus.budgetMegabytes,...risk===null?{}:{peakMegabytes:risk},host:{level:"calm",availableMegabytes:8000,guardMegabytes:1638}});
  const result={name:row.name,risk,threads:verdict?.threads??null};
  assert.equal(risk,oracle,row.name);
  assert.deepEqual(result,{name:row.name,risk:row.risk,threads:row.threads});
  return result;
});
console.log(JSON.stringify(rows));
