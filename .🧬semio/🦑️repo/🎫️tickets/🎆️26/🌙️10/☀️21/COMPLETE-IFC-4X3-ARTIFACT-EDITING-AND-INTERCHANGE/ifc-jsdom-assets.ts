import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";

const prototype = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const sha = (data: Uint8Array) => createHash("sha256").update(data).digest("hex");

export async function jsdomAssets() {
  const requested = process.env.IFC_POC_TEST_DIR, expected = process.env.IFC_EXPECTED_MANIFEST_SHA256;
  if (!requested && !expected) return { html: await readFile(join(prototype, "index.html"), "utf8"), entry: join(prototype, "app.ts"), verify: async () => {} };
  assert.ok(requested && expected && /^[a-f0-9]{64}$/.test(expected), "bundle mode needs IFC_POC_TEST_DIR and IFC_EXPECTED_MANIFEST_SHA256");
  const directory = resolve(requested);
  const verify = async () => {
    const manifest = await readFile(join(directory, ".ifc-poc.json"));
    assert.equal(sha(manifest), expected, "manifest pin");
    const files = JSON.parse(manifest.toString()).files;
    assert.ok(Array.isArray(files) && files.length === 8);
    const names = new Set<string>();
    for (const row of files) {
      assert.match(row.path, /^[A-Za-z0-9_.-]+$/);
      assert.ok(!names.has(row.path));
      names.add(row.path);
      const bytes = await readFile(join(directory, row.path));
      assert.equal(bytes.length, row.bytes, row.path);
      assert.equal(sha(bytes), row.sha256, row.path);
    }
    assert.ok(names.has("index.html") && names.has("app.js"));
  };
  await verify();
  return { html: await readFile(join(directory, "index.html"), "utf8"), entry: join(directory, "app.js"), verify };
}
