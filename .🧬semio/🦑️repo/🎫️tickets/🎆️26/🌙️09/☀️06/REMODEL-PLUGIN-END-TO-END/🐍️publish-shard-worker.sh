#!/bin/sh
# 📮️ Generates the browser shard worker from the sources of a playground copy and writes it over every published worker of the release profile in the machine store, so that the served shell runs the worker of that copy. Run it after the component build.
# Usage (repo root): sh <this file> [copy] [--check]     copy default ~/.rb/pg; --check only generates and parses, it writes nothing.
copy="${1:-$HOME/.rb/pg}"
bun=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
SEMIO_COPY="$copy" SEMIO_CHECK="$2" BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 exec "$bun" -e '
const { existsSync, readdirSync, writeFileSync } = require("node:fs");
const copy = process.env.SEMIO_COPY, root = "/Volumes/SemioBuild/state/b/p/m/browser/release", worker = "modules/🧵️shard/🟨️shard-worker.js";
const { shardWorkerSource } = await import(`${copy}/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts`);
const source = shardWorkerSource();
new Bun.Transpiler({ loader: "js" }).transformSync(source);
const instances = existsSync(`${root}/instances`) ? readdirSync(`${root}/instances`).map(name => `${root}/instances/${name}/remodel/${worker}`) : [];
const targets = [`${root}/${worker}`, ...instances].filter(existsSync);
if (targets.length === 0) throw new Error("no published shard worker under " + root);
if (process.env.SEMIO_CHECK !== "--check") for (const path of targets) writeFileSync(path, source);
console.log(`shard worker ${source.length} characters, grant rewrite ${source.includes("setWasmMemoryMaximum") ? "in" : "NOT in"}, ${process.env.SEMIO_CHECK === "--check" ? "would replace" : "replaced"} ${targets.length} published copies`);
'
