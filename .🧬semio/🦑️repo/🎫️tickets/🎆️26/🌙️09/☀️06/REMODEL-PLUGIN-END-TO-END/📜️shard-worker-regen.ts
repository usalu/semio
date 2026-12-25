/** 🧵️ Writes the shard worker of the build tree's sources into its built plugin-module roots. Usage: bun 📜️shard-worker-regen.ts <out> */
import { writeFileSync } from "node:fs";
import { homedir } from "node:os";
const source = await import(`${homedir()}/.rb/pg/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts`);
writeFileSync(process.argv[2]!, source.shardWorkerSource());
