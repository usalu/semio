/** 🧵️ Writes the packed shard worker from the same source root as the prepared component. */
import { createHash } from "node:crypto";
import { writeFileSync } from "node:fs";
import { resolve } from "node:path";

const [out, root] = process.argv.slice(2);
if (!out || !root || process.argv.length !== 4) throw Error("usage: shard-worker-regen.ts <worker output> <component source root>");
const source = resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts");
const { shardWorkerSource } = await import(source);
const generated = shardWorkerSource();
const expected = process.env.SEMIO_REMODEL_MANIFEST_SOURCE_SHA256;
const actual = createHash("sha256").update(generated).digest("hex");
if (expected !== undefined && expected !== actual) throw Error(`frozen worker source mismatch: expected ${expected}, generated ${actual}`);
if (!/stage: ?"failed", ?loadedBytes: ?0/.test(generated)) throw Error("the worker source does not report a failed manifest");
writeFileSync(out, generated);
