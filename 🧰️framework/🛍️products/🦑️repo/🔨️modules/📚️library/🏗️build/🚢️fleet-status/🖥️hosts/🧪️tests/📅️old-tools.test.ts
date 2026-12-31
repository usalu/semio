import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {test} from "node:test";
import {hostsFindingLinesV1,hostsReportV1,hostsTextLinesV1,oldToolsFindingsV1,validateHostsReportV1} from "../🟦️.ts";
import {runFleetHostsCliV1,type HostsReadersV1} from "../⌨️command/🟦️.ts";
import {readHostsSummaryLineV1} from "../📇️summary/🟦️.ts";

const fixture=JSON.parse(readFileSync(new URL("./🧫️old-tools.json",import.meta.url),"utf8")) as {atMs:number;cases:{name:string;promoted:Record<string,unknown>;refusals?:Record<string,unknown>;waiters?:Record<string,unknown>;expected:unknown[];lines:{en:string[];de:string[]}}[]};
type Records=Readonly<Record<"promoted.json"|"promotion-failure.json"|"waiters.json",Record<string,unknown>>>;
const recordsOf=(row:{promoted:Record<string,unknown>;refusals?:Record<string,unknown>;waiters?:Record<string,unknown>}):Records=>({"promoted.json":row.promoted,"promotion-failure.json":row.refusals??{},"waiters.json":row.waiters??{}});
const readers=(records:Records):HostsReadersV1=>({
 store:async()=>"/store",scheduler:async()=>undefined,
 list:async path=>path.endsWith("origins")?Object.keys(records["promoted.json"]):[],
 read:async path=>{const [origin,name]=path.split(/[\\/]/u).slice(-2),value=records[name as keyof Records]?.[origin!];return value===undefined||value===null?undefined:typeof value==="string"?value:JSON.stringify(value);},
});

for(const row of fixture.cases){
 test("old-tools: "+row.name,()=>{
  assert.deepEqual(oldToolsFindingsV1(row.promoted,fixture.atMs,row.refusals,row.waiters),row.expected);
  const report=hostsReportV1({atMs:fixture.atMs,origins:Object.keys(row.promoted),records:{},mirrors:{},machines:{},workers:{},outletWatts:null,sources:[],promoted:row.promoted,refusals:row.refusals,waiting:row.waiters});
  assert.deepEqual(validateHostsReportV1(report),[]);
  for(const language of ["en","de"] as const){
   assert.deepEqual(hostsFindingLinesV1(language,report),row.lines[language]);
   assert.deepEqual(hostsTextLinesV1(language,report).slice(1,1+row.lines[language].length),row.lines[language]);
  }
 });
 test("hosts command and summary read the promotion records: "+row.name,async()=>{
  const out:string[]=[],ports={readers:readers(recordsOf(row)),now:()=>fixture.atMs};
  assert.equal(await runFleetHostsCliV1("/w",["status","--section=hosts","--json","--language=en"],{},line=>out.push(line),ports),0);
  assert.deepEqual(JSON.parse(out[0]!).findings??[],row.expected);
  assert.deepEqual((await readHostsSummaryLineV1("/w",{},"de",fixture.atMs,ports.readers)).split("\n").slice(0,-1),row.lines.de);
 });
}

test("a reason record that is oversized or cannot be read says nothing, claims nothing and keeps the finding",async()=>{
 const row=fixture.cases.find(entry=>entry.name==="a refusal wins over waiting")!,whole=readers(recordsOf(row));
 const spoiled=(spoil:(text:string)=>string):HostsReadersV1=>({...whole,read:async path=>{const text=await whole.read(path),name=path.split(/[\\/]/u).at(-1)!;return text===undefined||(name!=="promotion-failure.json"&&name!=="waiters.json")?text:spoil(text);}});
 for(const port of [spoiled(text=>text+" ".repeat(8193)),spoiled(()=>{throw Error("unreadable");})]){
  const out:string[]=[];
  assert.equal(await runFleetHostsCliV1("/w",["status","--section=hosts","--json","--language=en"],{},line=>out.push(line),{readers:port,now:()=>fixture.atMs}),0);
  assert.deepEqual(JSON.parse(out[0]!).findings.map((finding:{id:string;why?:unknown})=>[finding.id,finding.why]),[["old-tools",undefined]]);
 }
});
