import assert from "node:assert/strict";
import {execFileSync} from "node:child_process";
import {readFileSync,mkdirSync} from "node:fs";
import {dirname,join} from "node:path";
import {pathToFileURL} from "node:url";

const root=process.cwd(), physical=process.env.SEMIO_PROOF_SEED_RUNTIME;
if (!physical) throw Error("Exact private seed runtime directory required");
const launcher=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher");
const registry=JSON.parse(readFileSync(join(launcher,"🗂️registry/🔣️.json"),"utf8"));
const {provisionBootstrapRuntimeV1}=await import(pathToFileURL(join(launcher,"📥️install/🧊️runtime.mjs")).href);
mkdirSync(physical,{recursive:true});
process.env.SEMIO_RUNTIME_CACHE=join(physical,"runtime");
const signal=AbortSignal.timeout(60000);
let probes=0;
const acquire=()=>provisionBootstrapRuntimeV1(physical,registry,signal,()=>signal.throwIfAborted(),async(program,version)=>{
 assert.equal(execFileSync(program,["--version"],{encoding:"utf8"}).trim(),version);probes++;
});
const first=await acquire();
assert.equal(first.version,registry.runtimes[registry.selected].version);
assert.deepEqual(await acquire(),first);
assert.equal(probes,2);
const receipt=JSON.parse(readFileSync(join(dirname(first.path),".toolchain.json"),"utf8"));
assert.equal(receipt.archive,registry.runtimes[registry.selected].distributions.find(row=>row.platform===process.platform&&row.arch===process.arch&&row.sha256===receipt.archive)?.sha256);
console.log("Cold runtime acquired from its pinned archive and reused the verified receipt");
