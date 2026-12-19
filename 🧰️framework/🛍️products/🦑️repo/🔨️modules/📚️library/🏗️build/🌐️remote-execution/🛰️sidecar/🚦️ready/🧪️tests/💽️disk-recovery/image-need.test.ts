/** 🖼️ Contract: the megabytes a cache image asked of the host volume are read from the fault of the failed stage and become the disk need of the stage, so the readiness loop collects before it retries instead of failing the same way for ever; Python's `re` reads the same table independently.
 * @see ./image-need.json */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{READY_POLICY_V1 as P,readyDiskShortV1,readyImageNeedMegabytesV1,type ReadyFilesystemFactsV1}from"../../🟦️.ts";
import fixture from"./image-need.json"with{type:"json"};

const MB=1048576,PATH="/ws/.cache";

test("the fault of an image that does not fit names the need",()=>{
 for(const row of fixture.faults)expect(readyImageNeedMegabytesV1(row.fault),row.name).toBe(row.need);
 expect(readyImageNeedMegabytesV1(undefined)).toBeNull();
});

test("Python re reads the same needs from the fixture",()=>{
 const run=spawnSync("python3",["-I","-c","import json,re,sys;p,rows=json.load(sys.stdin);print(json.dumps([int(m.group(1)) if r['fault'] and (m:=re.search(p,r['fault'])) else None for r in rows]))"],{input:JSON.stringify([P.imageNeedPattern,fixture.faults]),encoding:"utf8"});
 expect(run.status).toBe(0);
 expect(JSON.parse(run.stdout)).toEqual(fixture.faults.map(row=>row.need));
});

test("an image need larger than the declared need of the stage makes the stage short on a volume that could start it otherwise",()=>{
 for(const row of fixture.volumes){
  const facts=(path:string):ReadyFilesystemFactsV1|null=>path===PATH?{freeBytes:row.freeMegabytes*MB,freeInodes:5_000_000,totalBytes:row.totalMegabytes*MB,totalInodes:50_000_000}:null;
  const short=readyDiskShortV1({stage:row.stage,paths:[PATH],facts,imageNeedMegabytes:row.imageNeed});
  expect(short===null?null:{needed:short.needed,available:short.available},row.name).toEqual(row.short);
 }
});
