import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { optionalPrune, pruneKeptAndBlobs, type PrunePort, type PruneProgress } from "./fleet-prune-progress-candidate.ts";
const f=JSON.parse(await readFile(new URL("./fleet-prune-progress-cases.json",import.meta.url),"utf8"));
const manifests=f.kept.map((row:any)=>({index:{sha256:row.index}}));
const removed:string[]=[],events:PruneProgress[]=[];let cancelled=false,entered=0;
const owner={check:()=>{if(cancelled)throw Error("cancelled");},progress:(row:PruneProgress)=>{events.push(row);}};
const makePort=(bad=false):PrunePort=>({
  index:async (m:any)=>{entered++;const found=f.kept.find((x:any)=>x.index===m.index.sha256);return bad&&entered===2?undefined:{units:found.units.map((sha256:string)=>({sha256}))} as any;},
  blobs:async function*(){for(const blob of f.blobs)yield blob;},remove:async blob=>{removed.push(blob.name);},
});
const expected=f.blobs.filter((b:any)=>!new Set(f.kept.flatMap((k:any)=>[k.index,...k.units])).has(b.name)&&f.now-b.mtimeMs>3_600_000).map((b:any)=>b.name);
assert.deepEqual(expected,f.expectedRemoved);
assert.equal(await pruneKeptAndBlobs(manifests,f.now,makePort(),owner),1);assert.deepEqual(removed,expected);assert.equal(events.at(-1)?.phase,"done");assert.equal(events.at(-1)?.indices,2);
removed.length=0;events.length=0;entered=0;assert.equal(await pruneKeptAndBlobs(manifests,f.now,makePort(true),owner),0);assert.deepEqual(removed,[]);assert(!events.some(e=>e.phase==="blob"));
entered=0;cancelled=false;const cancelIndex:PrunePort={...makePort(),index:async()=>{cancelled=true;return undefined;}};
await assert.rejects(pruneKeptAndBlobs(manifests,f.now,cancelIndex,owner),/cancelled/);assert.deepEqual(removed,[]);
cancelled=false;const failedIndex:PrunePort={...makePort(),index:async()=>{throw Error("index read failed");}};
await assert.rejects(pruneKeptAndBlobs(manifests,f.now,failedIndex,owner),/index read failed/);assert.deepEqual(removed,[]);
cancelled=false;await optionalPrune(async()=>{throw Error("ordinary maintenance failure");},owner);
await assert.rejects(optionalPrune(async()=>{cancelled=true;throw Error("other");},owner),/cancelled/);
cancelled=false;removed.length=0;events.length=0;const stop={...owner,progress:(row:PruneProgress)=>{events.push(row);if(row.phase==="blob")cancelled=true;}};
await assert.rejects(pruneKeptAndBlobs(manifests,f.now,makePort(),stop),/cancelled/);assert.deepEqual(removed,[]);
console.log("verified coverage, stale eligibility, progress, invalid-index barrier and owner cancellation passed; isolated fake port only");
