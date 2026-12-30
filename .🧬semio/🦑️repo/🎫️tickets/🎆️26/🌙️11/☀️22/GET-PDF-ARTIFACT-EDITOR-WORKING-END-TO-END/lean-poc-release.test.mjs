import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { test } from "node:test";
const driver=fileURLToPath(new URL("./build-poc-release-lean.cjs",import.meta.url));
const run=(...args)=>spawnSync(process.execPath,[driver,...args],{encoding:"utf8"});
test("lean PoC plan preserves capacity, compile, assembly and profile",()=>{
 for(const n of [1792,2304,2560,4096,5632,6144]){const r=run("probe-lean","probe-lean-site","--plan",String(n));assert.equal(r.status,0,r.stderr);const p=JSON.parse(r.stdout);assert.deepEqual(p.profile,{finalLto:"off",snapshotCgu:32,finalCgu:32,linkMap:false});assert.deepEqual(p.compile.slice(0,5),["repo","capacity","run",`--memory=${n}`,"--"]);assert.equal(p.compile[5],process.execPath);assert.match(p.compile[6],/build-current-slim\.cjs$/);assert.equal(p.assemble[0],process.execPath);assert.match(p.assemble[1],/assemble-current-release\.cjs$/)}
 for(const n of ["0","1793","4097","5633","x"])assert.notEqual(run("probe-lean","probe-lean-site","--plan",n).status,0);
});
