import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {test} from "node:test";
import {hostsFindingLinesV1,hostsReportV1,hostsTextLinesV1,oldToolsFindingsV1,validateHostsReportV1} from "../🟦️.ts";
import {runFleetHostsCliV1,type HostsReadersV1} from "../⌨️command/🟦️.ts";
import {readHostsSummaryLineV1} from "../📇️summary/🟦️.ts";

const fixture=JSON.parse(readFileSync(new URL("./🧫️old-tools.json",import.meta.url),"utf8")) as {atMs:number;cases:{name:string;promoted:Record<string,unknown>;expected:unknown[];lines:{en:string[];de:string[]}}[]};
const readers=(promoted:Record<string,unknown>):HostsReadersV1=>({
 store:async()=>"/store",scheduler:async()=>undefined,
 list:async path=>path.endsWith("origins")?Object.keys(promoted):[],
 read:async path=>{const [origin,name]=path.split(/[\\/]/u).slice(-2),value=promoted[origin!];return name!=="promoted.json"||value===null?undefined:typeof value==="string"?value:JSON.stringify(value);},
});

for(const row of fixture.cases){
 test("old-tools: "+row.name,()=>{
  assert.deepEqual(oldToolsFindingsV1(row.promoted,fixture.atMs),row.expected);
  const report=hostsReportV1({atMs:fixture.atMs,origins:Object.keys(row.promoted),records:{},mirrors:{},machines:{},workers:{},outletWatts:null,sources:[],promoted:row.promoted});
  assert.deepEqual(validateHostsReportV1(report),[]);
  for(const language of ["en","de"] as const){
   assert.deepEqual(hostsFindingLinesV1(language,report),row.lines[language]);
   assert.deepEqual(hostsTextLinesV1(language,report).slice(1,1+row.lines[language].length),row.lines[language]);
  }
 });
 test("hosts command and summary read the promotion records: "+row.name,async()=>{
  const out:string[]=[],ports={readers:readers(row.promoted),now:()=>fixture.atMs};
  assert.equal(await runFleetHostsCliV1("/w",["status","--section=hosts","--json","--language=en"],{},line=>out.push(line),ports),0);
  assert.deepEqual(JSON.parse(out[0]!).findings??[],row.expected);
  assert.deepEqual((await readHostsSummaryLineV1("/w",{},"de",fixture.atMs,ports.readers)).split("\n").slice(0,-1),row.lines.de);
 });
}
