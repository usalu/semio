import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { blake3 } from "@noble/hashes/blake3.js";
import { deliverRetainedZipPlan } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📤️export-effects/🗜️retained-zip/🟦️.ts";
import { beginCurrentByteFileReadV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🛰️runtime-singletons/current-byte-files.ts";
import { writeByteFile } from "../../../../../../../🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";

const [planPath, meshPath, outputPath] = process.argv.slice(2);
const glb = await readFile(meshPath);
const blobs = new Map<string, Uint8Array>();
const file = await writeByteFile(glb.length, async (from, to) => glb.subarray(from, to), async pages => {
  for (const { hash, bytes } of pages) {
    assert.equal(hash, Buffer.from(blake3(bytes)).toString("hex"));
    blobs.set(hash, bytes);
  }
});
const ref = `${file.root}:${file.byteSize}b`;
const url = `semio-blob:${ref}`;
const receipt = { version: 1, generation: "7", incarnation: "19", revision: "b".repeat(64) };
const controller = new AbortController();
if (planPath === "--reference") {
  console.log(url);
  process.exit(0);
}
const plan = await readFile(planPath, "utf8");
const parts: Uint8Array[] = [];
await deliverRetainedZipPlan("proof.zip", "application/zip", plan, {
  signal: controller.signal,
  active: () => true,
  beginRead: revision => beginCurrentByteFileReadV1(async request => {
    assert.ok(request === "identity" || request === url);
    return JSON.stringify({ ...receipt, references: request === "identity" ? [] : [ref] });
  }, async hash => blobs.get(hash), { signal: controller.signal, active: () => true }, revision),
  sinkFactory: async () => ({
    write: async chunk => { parts.push(chunk); },
    close: async () => { await writeFile(outputPath, Buffer.concat(parts)); },
    abort: async reason => { throw reason; },
  }),
});
