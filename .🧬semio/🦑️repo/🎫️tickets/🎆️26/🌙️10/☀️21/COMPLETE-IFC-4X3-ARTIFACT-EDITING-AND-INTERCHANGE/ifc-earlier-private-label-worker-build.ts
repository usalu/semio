import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pins, plugin, proto, updates } from "./ifc-earlier-private-label-shadow.ts";

const sourceNames = ["ifc-earlier-private-label-shadow.ts", "ifc-earlier-private-label-core.ts"];
const sources = await Promise.all(sourceNames.map(async file => ({ file, sha256: createHash("sha256").update(await readFile(join(import.meta.dirname, file))).digest("hex") })));
const result = await Bun.build({ entrypoints: [resolve(proto, "edition-worker.ts")], target: "browser", format: "esm", write: false, plugins: [plugin] });
assert.equal(result.success, true, result.logs.map(String).join("\n"));
assert.equal(result.outputs.length, 1);
for (const [file, pin] of Object.entries(pins)) assert.equal(createHash("sha256").update(await readFile(file)).digest("hex"), pin, `source changed: ${file}`);
for (const source of sources) assert.equal(createHash("sha256").update(await readFile(join(import.meta.dirname, source.file))).digest("hex"), source.sha256, `source changed: ${source.file}`);
const bytes = Buffer.from(await result.outputs[0]!.arrayBuffer()), name = `ifc-label-worker-${process.pid}.js`, path = join(import.meta.dirname, "🗑️generated", name);
await writeFile(path, bytes, { flag: "wx" });
console.log(JSON.stringify({ path, bytes: bytes.length, sha256: createHash("sha256").update(bytes).digest("hex"), shadowFiles: updates.size, sources }));
