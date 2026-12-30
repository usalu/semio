import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";
import { test } from "node:test";
import assert from "node:assert/strict";
import { discoverBroker } from "./real-broker-discovery.mjs";
const root=new URL("./🗑️generated/out3/",import.meta.url), manifest=JSON.parse(await readFile(new URL("./🗑️generated/out3-offline-manifest.json",import.meta.url)));
const found=await discoverBroker(fileURLToPath(root),manifest);
test("bootstrap graph selects exactly one audited built broker",()=>{assert.match(found.host,/host-ports-/);assert.match(found.worker,/plugin-module-store-/);assert.ok(found.reachableModules>0);assert.deepEqual(found.dependencies,[])});
test("changed worker or missing host cannot be admitted",async()=>{
 const bad=structuredClone(manifest);bad.assets.find(x=>x.url===found.worker).sha256="0".repeat(64);await assert.rejects(discoverBroker(fileURLToPath(root),bad),/digest mismatch/);
 const missing=structuredClone(manifest);missing.assets=missing.assets.filter(x=>x.url!==found.host);await assert.rejects(discoverBroker(fileURLToPath(root),missing),/broker binding/);
});
test("Python independently hashes the selected worker",()=>{
 const code="import hashlib,sys\nh=hashlib.sha256()\nwith open(sys.argv[1],'rb') as f:\n while True:\n  b=f.read(1048576)\n  if not b: break\n  h.update(b)\nprint(h.hexdigest())";
 const path=fileURLToPath(new URL(found.worker.slice(1),root)),result=spawnSync("python3",["-c",code,path],{encoding:"utf8"});assert.equal(result.status,0,result.stderr);assert.equal(result.stdout.trim(),found.sha256);
});
