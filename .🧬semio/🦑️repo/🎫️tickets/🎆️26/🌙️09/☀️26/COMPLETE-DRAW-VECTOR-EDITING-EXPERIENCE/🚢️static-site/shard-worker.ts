/** 🧵️ Writes the shard worker the snapshot's sources describe over the one among its products, so a changed worker source is never shipped as the older finished file. Usage: bun shard-worker.ts <snapshot> <mode> */
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { createHash } from "node:crypto";

const [snapshot, mode] = process.argv.slice(2);
const { shardWorkerSource } = await import(`${snapshot}/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts`);
const file = `${snapshot}/.cache/b/p/m/browser/${mode}/modules/🧵️shard/🟨️shard-worker.js`, source: string = shardWorkerSource(), digest = (text: string) => createHash("sha256").update(text).digest("hex").slice(0, 12);
if (!existsSync(file)) throw new Error(`no shard worker among the products: ${file}`);
const product = readFileSync(file, "utf8");
if (product !== source) writeFileSync(file, source);
console.log(`[release] shard worker ${digest(source)}${product === source ? "" : ` (the finished product was ${digest(product)}; written from the sources)`}`);
