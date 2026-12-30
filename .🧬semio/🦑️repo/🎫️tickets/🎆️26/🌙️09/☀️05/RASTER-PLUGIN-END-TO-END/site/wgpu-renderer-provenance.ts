/** 🧾️ Verification of the renderer portion of a prepared-playground ready record. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { realpath } from "node:fs/promises";
import { isAbsolute, join, relative, sep } from "node:path";
import { withVerifiedCheckoutSnapshotV1 } from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { validateJsonSchemaSubset } from "../../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/📸️prepared/🧬️schema/wgpu-ready.json" with { type: "json" };

export type WgpuReady = { version: 1; sourceDigest: string; sourceRoot: string; renderer: string; files: Record<string, string> };
const digest = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");

/** 🔐️ Verifies the exact roster against bytes, including missing and duplicate entries. */
export function verifyWgpuRendererBytes(record: WgpuReady, entries: readonly { name: string; bytes: Uint8Array }[]): void {
  assert.deepEqual(validateJsonSchemaSubset(schema, record), [], "Invalid prepared WGPU ready record");
  const rows = new Map<string, Uint8Array>();
  for (const entry of entries) { assert.ok(!rows.has(entry.name), "Duplicate renderer file"); rows.set(entry.name, entry.bytes); }
  assert.equal(rows.size, Object.keys(record.files).length, "Renderer roster extent changed");
  for (const [name, expected] of Object.entries(record.files)) { const bytes = rows.get(name); assert.ok(bytes, `Missing renderer file ${name}`); assert.equal(digest(bytes), expected, `Renderer file changed: ${name}`); }
}

/** 📸️ Holds and byte-verifies the issued checkout around the caller's renderer observation. */
export async function withPreparedWgpuRenderer<T>(record: WgpuReady, workspace: string, expectedCut: string, signal: AbortSignal, body: () => Promise<T>): Promise<T> {
  signal.throwIfAborted();
  assert.deepEqual(validateJsonSchemaSubset(schema, record), [], "Invalid prepared WGPU ready record");
  assert.match(expectedCut, /^[0-9a-f]{64}$/u); assert.equal(record.sourceDigest, expectedCut);
  assert.ok(isAbsolute(record.sourceRoot) && isAbsolute(record.renderer), "Prepared paths must be absolute");
  return withVerifiedCheckoutSnapshotV1({ workspace, digest: expectedCut, signal, immutableFiles: true }, async held => {
    assert.equal(await realpath(record.sourceRoot), held.physicalRoot, "Ready record names a different held checkout");
    await held.requireFiles([
      "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🦀️.rs",
      "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/📨️receive/🟦️.ts",
      "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖥️app/🦀️.rs",
    ]);
    const root = await realpath(record.renderer);
    const verify = async () => {
      for (const [name, expected] of Object.entries(record.files)) {
        signal.throwIfAborted(); const path = await realpath(join(root, name)); const rel = relative(root, path);
        assert.ok(rel && rel !== ".." && !rel.startsWith(`..${sep}`) && !isAbsolute(rel), "Renderer file escapes its roster root");
        const hash = createHash("sha256");
        for await (const chunk of createReadStream(path, { signal })) hash.update(chunk as Buffer);
        assert.equal(hash.digest("hex"), expected, `Renderer file changed: ${name}`);
      }
    };
    await verify(); const result = await body(); await verify(); return result;
  });
}
