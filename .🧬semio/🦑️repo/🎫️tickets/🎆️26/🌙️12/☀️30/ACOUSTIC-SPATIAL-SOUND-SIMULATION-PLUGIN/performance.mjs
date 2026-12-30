import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const app = resolve("✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic");
const { simulate, coverageRow } = await import(pathToFileURL(join(app, "engine.mjs")).href);
const fixture = JSON.parse(readFileSync(join(app, "scene.fixture.json"), "utf8"));
const grid = {height:1.5,columns:32,rows:32};
const source = fixture.scene.sources[0];
const coverage = () => {
  let total = 0, slowest = 0;
  for (let row = 0; row < grid.rows; row++) {
    const start = performance.now();
    const cells = coverageRow(fixture.scene, source.id, grid, row);
    const duration = performance.now() - start;
    assert.equal(cells.length, grid.columns);
    total += duration;
    slowest = Math.max(slowest, duration);
  }
  return { total, slowest };
};
const room = structuredClone(fixture.scene);
room.sources = Array.from({length:8},(_,index)=>({id:"source-"+index,position:{x:1+index/2,y:1,z:1.25},power:1,heading:0,directivity:"omni"}));
room.receivers = Array.from({length:8},(_,index)=>({id:"listener-"+index,position:{x:1+index/2,y:3,z:1.5},heading:index*35-120}));
assert.equal(simulate(room).pairs.length,64);
coverage();
const trials = Array.from({length:5},coverage);
const pairTimes = Array.from({length:5},()=>{
  const start = performance.now();
  assert.equal(simulate(room).pairs.length,64);
  return performance.now() - start;
});
const range = (times) => Math.min(...times).toFixed(1)+"–"+Math.max(...times).toFixed(1)+" ms";
const record = [
  "# Acoustic performance check",
  "",
  "The registered Bun runtime exercised the production browser engine on this host. One warm-up preceded five measured runs for each case. The results describe local compute and do not measure display, worker queues, or audio rendering.",
  "",
  "- A 32 × 32 coverage grid for the shared room fixture took "+range(trials.map(t=>t.total))+". The slowest row took "+Math.max(...trials.map(t=>t.slowest)).toFixed(1)+" ms.",
  "- A room at the supported maximum of eight sources and eight listeners produced all 64 pairs in "+range(pairTimes)+". Every listener had its own heading.",
  "",
].join("\n");
writeFileSync(join(dirname(fileURLToPath(import.meta.url)),"PERFORMANCE.md"),record);
console.log("Acoustic performance check finished for 1,024-cell coverage and 64 source–listener pairs.");
