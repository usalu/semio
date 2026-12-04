/** 💽️ Contract: a worker's free disk and what fills it travel from the `partitions.json` it publishes into `repo fleet status`: the reading (images, ticket output, largest partition) and its level are the ones of the language-agnostic fixture, checked against an independent Python oracle, the finding `worker-disk-low` is raised below the declared thresholds in both languages, a stale reading is not judged, and the reader takes the record from the fleet store.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {spawnSync} from "node:child_process";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import corpus from "../../🧪️tests/🧫️fixtures/🔣️.json" with {type:"json"};
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import {formatFleetReportV1,formatFleetSummaryV1,summarizeFleetReportV1,summarizeFleetV1,validateFleetFactsV1,validateFleetReportV1,type FleetFactsV1} from "../../🟦️.ts";
import {readFleetWorkerDisksV1} from "../../📥️readers/🟦️.ts";
import {fleetWorkerDiskLevelV1,fleetWorkerDiskV1} from "../🟦️.ts";

const limits=schema.definitions.Policy.const.findings,GiB=2**30;
const base=(corpus.cases as unknown as {id:string;facts:FleetFactsV1}[]).find(row=>row.id==="warden-reported-alarm")!.facts;
const withDisk=(disks:Readonly<Record<string,unknown>>):FleetFactsV1=>({...base,workers:{...base.workers!,rows:base.workers!.rows.map(row=>row.origin in disks?{...row,disk:disks[row.origin]}:row)}} as FleetFactsV1);
const disk=(free:number,age=0)=>({ageSeconds:age,freeBytes:free,totalBytes:228*GiB,imagesBytes:181*GiB,ticketOutputBytes:23*GiB,largest:{name:"r",bytes:96*GiB}});

test("every reading and level of the fixture holds",()=>{
 for(const row of fixture.cases){
  const got=fleetWorkerDiskV1(row.record,row.nowMs);
  expect(got,row.name).toEqual(row.disk as never);
  expect(fleetWorkerDiskLevelV1(got),row.name).toBe(row.level as never);
 }
});

test("the independent Python oracle reaches the same readings and levels",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect(run.stderr).toBe("");expect(run.stdout).toContain(" 0 mismatches");expect(run.status).toBe(0);
});

test("the thresholds are declared, ordered and below what one stage needs to start",()=>{
 expect(limits.workerDiskCriticalBytes).toBeLessThan(limits.workerDiskLowBytes);
 expect(limits.workerDiskStaleSeconds).toBeGreaterThan(0);
});

test("a disk below the low threshold raises worker-disk-low as a warning, below the critical one as an alert, in both languages, and the report stays valid",()=>{
 const facts=withDisk({"g1-m04":disk(20*GiB),"g1-m09":disk(2*GiB),"unknown-origin":disk(GiB)});
 expect(validateFleetFactsV1(facts)).toEqual([]);
 const en=summarizeFleetV1(facts,"en"),de=summarizeFleetV1(facts,"de");
 expect(validateFleetReportV1(en)).toEqual([]);expect(validateFleetReportV1(de)).toEqual([]);
 const found=(report:typeof en)=>report.findings.filter(row=>row.id==="worker-disk-low").map(row=>`${row.subject}:${row.severity}`).sort();
 expect(found(en)).toEqual(["g1-m04:warn","g1-m09:alert"]);
 expect(en.findings.find(row=>row.subject==="g1-m09"&&row.id==="worker-disk-low")!.text).toBe("worker g1-m09 has 2 GiB of 228 GiB free on its disk, below 8 GiB; its cache images hold 181 GiB, the local ticket output 23 GiB, the largest consumer is r 96 GiB");
 expect(de.findings.find(row=>row.subject==="g1-m09"&&row.id==="worker-disk-low")!.text).toContain("Platte frei, unter 8 GiB");
 const compact=summarizeFleetReportV1(en);
 expect((compact.workers!.rows as {origin:string;diskFreeBytes?:number}[]).find(row=>row.origin==="g1-m09")!.diskFreeBytes).toBe(2*GiB);
 expect(formatFleetSummaryV1("en",compact).join("\n")).toContain("disk 2 GiB free");
 const lines=formatFleetReportV1("en",en,20,new Set(["workers"])).join("\n");
 expect(lines).toContain("disk 2 GiB of 228 GiB free");
});

test("a disk at the low threshold, a stale reading and a worker without a reading raise nothing",()=>{
 const facts=withDisk({"g1-m04":disk(limits.workerDiskLowBytes),"g1-m09":disk(GiB,limits.workerDiskStaleSeconds+1)});
 expect(summarizeFleetV1(facts,"en").findings.filter(row=>row.id==="worker-disk-low")).toEqual([]);
 expect(summarizeFleetV1(base,"en").findings.filter(row=>row.id==="worker-disk-low")).toEqual([]);
 expect(formatFleetReportV1("de",summarizeFleetV1(facts,"de"),20,new Set(["workers"])).join("\n")).toContain("Plattenmessung");
});

test("the reader takes the disk of every origin from its published partitions.json and skips a missing or oversized record",async()=>{
 const store=mkdtempSync(join(tmpdir(),"worker-disk-"));
 try{
  const put=(origin:string,text:string)=>{mkdirSync(join(store,"v1","origins",origin),{recursive:true});writeFileSync(join(store,"v1","origins",origin,"partitions.json"),text);};
  const now=1795939400000;
  put("a",JSON.stringify({atMs:now-5000,partitions:[{name:"r",allocatedBytes:10,top:[{path:"fixed.dmg",allocatedBytes:10}]}],volume:{freeBytes:3*GiB,totalBytes:228*GiB}}));
  put("b","{broken");
  put("c"," ".repeat(schema.definitions.Policy.const.readers.maximumMemoryRecordBytes+1));
  const rows=await readFleetWorkerDisksV1(store,["a","b","c","d"],now);
  expect([...rows.keys()]).toEqual(["a"]);
  expect(rows.get("a")).toEqual({ageSeconds:5,freeBytes:3*GiB,totalBytes:228*GiB,imagesBytes:10,ticketOutputBytes:0,largest:{name:"r",bytes:10}});
 }finally{rmSync(store,{recursive:true,force:true});}
});
