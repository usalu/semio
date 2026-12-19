/** 🤝️ Contract: a successor of a hand-over that scans with `await` takes no connection before its index is read: the `ready` event (with every entry of the predecessor indexed) comes before the `listening` event, and the predecessor answers every request meanwhile; with `background` the listener comes first (the cold start). */
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {startRemoteCacheServerV1} from "../../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const serve=(directory:string,options:Partial<Parameters<typeof startRemoteCacheServerV1>[0]>={})=>startRemoteCacheServerV1({directory,host:"127.0.0.1",port:0,maximumBytes:2**26,maximumEntryBytes:2**24,maximumAgeDays:30,defaultInstance:"main",tokens:{write:"w"},validation:"off",reusePort:true,...options});

for(const [mode,order] of Object.entries(vectors.orders))test(`a successor that scans in ${mode} mode reports ${order.before} before ${order.after}`,async()=>{
 const folder=mkdtempSync(join(tmpdir(),"rcache-index-first-"));scratch.push(folder);
 const first=await serve(folder);
 for(let index=0;index<vectors.entries;index++){const blob=`entry ${index}`;await fetch(`${first.url}/main/cas/${createHash("sha256").update(blob).digest("hex")}`,{method:"PUT",headers:{authorization:"Bearer w"},body:blob});}
 const stages:string[]=[];let entries=-1;
 const second=await serve(folder,{port:first.port,successor:true,startupScan:mode as "await"|"background",onEvent:event=>{stages.push(event.stage);if(event.stage==="ready")entries=(event as {entries?:number}).entries??-1;}});
 try{
  await second.store.indexed();
  const before=stages.indexOf(order.before),after=stages.indexOf(order.after);
  expect(before,stages.join(",")).toBeGreaterThanOrEqual(0);expect(after,stages.join(",")).toBeGreaterThanOrEqual(0);
  if(!("relaxed" in order))expect(before,stages.join(",")).toBeLessThan(after);
  expect(entries).toBe(first.store.usage().entries);
  const answer=await fetch(`${first.url}/healthz`);expect(answer.status).toBe(200);await answer.arrayBuffer();
 }finally{await second.stop();await first.stop();}
});
