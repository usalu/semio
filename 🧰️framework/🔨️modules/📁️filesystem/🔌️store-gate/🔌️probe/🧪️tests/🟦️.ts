/** 🔌️ Contract: a probe of the store root tells a volume that lists from one that answers a `stat` and blocks every open (`waiting-for-consent`), from one that does not answer at all (`stalled`) and from no mount (`missing`), and it never holds more than its own thread.
 * @see ./🧫️fixtures/🔣️.json the cases */
import {expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import {probeStoreAccessV1,storeAccessWorkerSourceV1} from "../🟦️.ts";

const workers:Record<string,string>={
 normal:storeAccessWorkerSourceV1,
 "blocks-after-stat":"self.onmessage=()=>{self.postMessage(\"statted\");};",
 "blocks-at-stat":"self.onmessage=()=>{};"
};

for(const row of fixture.cases)test(`the probe of ${row.name} ends as ${row.expect}`,async()=>{
 const directory=mkdtempSync(join(tmpdir(),"store-gate-probe-")),root=row.root==="directory"?directory:join(directory,"none"),started=Date.now();
 try{
  expect(await probeStoreAccessV1(root,fixture.deadlineMilliseconds,workers[row.worker])).toBe(row.expect as never);
  expect(Date.now()-started).toBeLessThan(fixture.limitMilliseconds);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a blocked probe is shared by the next caller instead of starting another thread",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"store-gate-probe-"));
 try{
  const first=probeStoreAccessV1(directory,fixture.deadlineMilliseconds,workers["blocks-after-stat"]),second=probeStoreAccessV1(directory,fixture.deadlineMilliseconds,workers.normal);
  expect(await Promise.all([first,second])).toEqual(["waiting-for-consent","waiting-for-consent"]);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
