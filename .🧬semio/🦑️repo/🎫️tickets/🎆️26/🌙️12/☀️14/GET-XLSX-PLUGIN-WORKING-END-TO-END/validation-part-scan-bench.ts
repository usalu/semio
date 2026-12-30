/** 📏 Measures a synthetic bounded path scan without claiming Store or UI latency. */
import assert from "node:assert/strict";
import {spawnSync} from "node:child_process";
import {mkdirSync, writeFileSync, readFileSync} from "node:fs";
import {dirname, join} from "node:path";
import {fileURLToPath} from "node:url";
const here=dirname(fileURLToPath(import.meta.url));
const out=join(here,"🗑️generated","validation-part-scan"); mkdirSync(out,{recursive:true});
const cargoHome=process.env.CARGO_HOME ?? join(process.env.HOME ?? process.env.USERPROFILE ?? "",".cargo");
const rustc=join(cargoHome,"bin",process.platform==="win32"?"rustc.exe":"rustc");
const exe=join(out,process.platform==="win32"?"scan.exe":"scan");
const build=spawnSync(rustc,["+nightly-2026-07-20","--edition=2024","-O",join(here,"validation-part-scan-bench.rs"),"-o",exe],{encoding:"utf8",timeout:120_000});
assert.equal(build.status,0,build.stderr||String(build.error));
const cases=JSON.parse(readFileSync(join(here,"validation-part-scan-cases.json"),"utf8")).cases;
for(const item of cases) for(const width of [1,8,32]) {
 const result=spawnSync(exe,["--case",String(width),item.target,...item.paths],{encoding:"utf8",timeout:10_000});
 assert.equal(result.status,0,item.id+": "+result.stderr);
 assert.equal(result.stdout.trim(),(item.first===null?"none":String(item.first))+" "+String(item.duplicate),item.id);
}
console.log(`${cases.length * 3} neutral exact-path and duplicate checks pass`);
const run=spawnSync(exe,[],{encoding:"utf8",timeout:120_000});
assert.equal(run.status,0,run.stderr||String(run.error));
writeFileSync(join(out,"result.csv"),run.stdout); console.log(run.stdout);
