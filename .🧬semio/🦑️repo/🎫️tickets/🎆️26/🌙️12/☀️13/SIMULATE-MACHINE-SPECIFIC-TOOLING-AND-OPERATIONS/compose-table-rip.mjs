import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { applyPatch, createPatch } from "diff";
const names=["wire","records","flow","flow-tests","sql-rust","sql-ts","sql-tests","semantic","fixtures","exhaustive","replay","catalog","editor","editor-projections","mounted-test"];
const files=new Map(),orig=new Map();
for(const name of names){
 const {plannedEdits}=await import("./stage-table-rip-"+name+".mjs");
 for(const [path,before,after] of plannedEdits){
  if(!orig.has(path))orig.set(path,before);
  const current=files.has(path)?files.get(path):before;
  let merged;
  if(before===null){assert.equal(current,null,path);merged=after;}
  else if(Buffer.isBuffer(before)){assert.deepEqual(current,before,path);merged=after;}
  else if(current===before)merged=after;
  else {merged=applyPatch(current,createPatch(path,before,after));assert.notEqual(merged,false,name+": "+path);}
  files.set(path,merged);
 }
}
for(const [path,text] of files){if(!path.endsWith(".rs"))continue;const r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(text),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,path+" "+r.stderr.toString());}
for(const [path,before] of orig){try{const live=await readFile(path);assert(before!==null,path+" unexpectedly exists");assert.deepEqual(live,Buffer.isBuffer(before)?before:Buffer.from(before),path+" changed during dry compose");}catch(e){if(e.code==="ENOENT"){assert.equal(before,null,path)}else throw e;}}
const db=[...files].find(([p])=>p.endsWith("🦀️.rs")&&p.includes("🪶️sqlite/📸️snapshot/"));assert(db&&db[1].includes('("process3_recipe_cold_saw_crosscut", 28)')&&db[1].includes('("process3_measure_table_rip", 71)'));
assert(!Bun.argv.includes("--apply"));console.log("Dry-composed "+files.size+" files against live mounted prefix; no production writes.");export const plannedEdits=[...files].map(([path,after])=>[path,orig.get(path),after]);
