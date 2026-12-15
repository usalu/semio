/** 🔌️ Contract: a probe of the store root tells a volume that lists from one that answers a `stat` and blocks every open (`waiting-for-consent`), from one that does not answer at all (`stalled`) and from no mount (`missing`), and it never holds more threads than the policy bound.
 * @see ./🧫️fixtures/🔣️.json the cases */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {probeStoreAccessV1,storeAccessWorkersV1,storeAccessWorkerSourceV1} from "../🟦️.ts";

const workers:Record<string,string>={
 normal:storeAccessWorkerSourceV1,
 "blocks-after-stat":"self.onmessage=()=>{self.postMessage(\"statted\");};",
 "blocks-at-stat":"self.onmessage=()=>{};"
};

for(const row of fixture.cases)test(`the probe of ${row.name} ends as ${row.expect}`,async()=>{
 const directory=mkdtempSync(join(tmpdir(),"store-gate-probe-")),root=row.root==="directory"?directory:join(directory,"none"),started=Date.now();
 try{
  expect<string>(await probeStoreAccessV1(root,fixture.deadlineMilliseconds,workers[row.worker])).toBe(row.expect);
  expect(Date.now()-started).toBeLessThan(fixture.limitMilliseconds);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a blocked probe is shared by the next caller instead of starting another thread",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"store-gate-probe-"));
 try{
  const first=probeStoreAccessV1(directory,fixture.deadlineMilliseconds,workers["blocks-after-stat"]),second=probeStoreAccessV1(directory,fixture.deadlineMilliseconds,workers.normal);
  expect<readonly string[]>(await Promise.all([first,second])).toEqual([fixture.concurrent.blocked,fixture.concurrent.blocked]);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("probing many distinct roots keeps no more probe threads than the policy bound",async()=>{
 const directories=Array.from({length:fixture.workerBound.distinctRoots},()=>mkdtempSync(join(tmpdir(),"store-gate-probe-")));
 try{
  expect(schema.definitions.Policy.const.maximumIdleProbeWorkers).toBe(fixture.workerBound.maximumIdleProbeWorkers);
  for(const directory of directories){
   expect<string>(await probeStoreAccessV1(directory,fixture.deadlineMilliseconds,workers.normal)).toBe("ok");
   expect(storeAccessWorkersV1()).toBeLessThanOrEqual(fixture.workerBound.maximumIdleProbeWorkers);
  }
 }finally{for(const directory of directories)rmSync(directory,{recursive:true,force:true});}
});

test("the thread of a root whose probe is blocked is never ended to make room",async()=>{
 const blocked=mkdtempSync(join(tmpdir(),"store-gate-probe-")),others=Array.from({length:fixture.workerBound.distinctRoots},()=>mkdtempSync(join(tmpdir(),"store-gate-probe-")));
 try{
  expect<string>(await probeStoreAccessV1(blocked,fixture.deadlineMilliseconds,workers["blocks-after-stat"])).toBe(fixture.workerBound.blockedStaysShared);
  for(const directory of others)await probeStoreAccessV1(directory,fixture.deadlineMilliseconds,workers.normal);
  expect<string>(await probeStoreAccessV1(blocked,fixture.deadlineMilliseconds,workers.normal)).toBe(fixture.workerBound.blockedStaysShared);
  expect(storeAccessWorkersV1()).toBeLessThanOrEqual(fixture.workerBound.maximumIdleProbeWorkers+1);
 }finally{for(const directory of [blocked,...others])rmSync(directory,{recursive:true,force:true});}
});

test.skipIf(process.platform==="win32")("a blocking physical open in the probe cannot retain the caller process",()=>{
 const oracle=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),process.execPath,import.meta.resolve("../🟦️.ts"),String(fixture.deadlineMilliseconds),String(fixture.limitMilliseconds)],{encoding:"utf8",timeout:fixture.limitMilliseconds+2000});
 expect(oracle.status,oracle.stderr).toBe(0);
 expect(JSON.parse(oracle.stdout)).toEqual(fixture.blockedOpen);
});
