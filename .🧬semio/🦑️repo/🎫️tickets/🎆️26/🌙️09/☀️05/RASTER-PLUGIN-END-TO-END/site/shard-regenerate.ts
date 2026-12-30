/** 🧵️ Writes the shard worker a tree's own sources produce: <bun> <this file> <tree>. */
import { writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const tree = resolve(process.argv[2]!);
process.chdir(tree);
const { shardWorkerSource } = await import(pathToFileURL(join(tree, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts")).href);
writeFileSync(join(tree, ".cache/b/p/m/browser/release/modules/🧵️shard/🟨️shard-worker.js"), shardWorkerSource());
