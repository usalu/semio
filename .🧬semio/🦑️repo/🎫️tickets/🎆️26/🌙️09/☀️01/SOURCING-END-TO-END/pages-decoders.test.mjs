import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { verifyPreviewDecoders } from "./pages-smoke.mjs";
import custodyCases from "./pages-decoder-custody.json" with { type: "json" };

const layout = JSON.parse(await readFile(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📇️layout.json", import.meta.url), "utf8"));
const owners = [...layout.chunks, ...layout.assets].filter(row => row.output.startsWith("🧊️model-decoders/"));
const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
await mkdir(generated, { recursive: true });
const folder = await mkdtemp(join(generated, "decoder-inventory-"));
try {
  const identity = "0123456789abcdef";
  const decoderPaths = owners.map(row => join(layout.bundles, row.output.replace("[hash]", "fixture")).split(/[/\\]/u).join("/"));
  const wasmOwners = owners.filter(row => row.output.endsWith(".wasm"));
  assert.ok(wasmOwners.length > 0);
  const bytes = new Map([
    ["index.html", Buffer.from(`<link rel="canonical" href="https://sourcing.semio-tech.com/"><meta name="semio-site" content="${identity}">`)],
    ["404.html", Buffer.alloc(0)],
    [".nojekyll", Buffer.alloc(0)],
  ]);
  for (const [index, owner] of owners.entries()) {
    bytes.set(decoderPaths[index], owner.kind === "source" ? await readFile(owner.source) : Buffer.from("export {}"));
  }
  for (const [path, content] of bytes) {
    await mkdir(dirname(join(folder, path)), { recursive: true });
    await writeFile(join(folder, path), content);
  }
  const files = Array.from(bytes, ([path, content]) => ({ path, bytes: content.length, sha256: createHash("sha256").update(content).digest("hex") }));
  await writeFile(join(folder, "semio-site.json"), JSON.stringify({ version: 1, site: identity, bytes: files.reduce((total, file) => total + file.bytes, 0), files }));
  assert.deepEqual(await verifyPreviewDecoders(folder), decoderPaths);
  const actual = [];
  for (const row of custodyCases) {
    const index = owners.findIndex(owner => owner.kind === "source" && owner.output.endsWith(row.kind === "source-javascript" ? ".js" : ".wasm"));
    const path = decoderPaths[index];
    const payload = row.bytesHex === undefined ? Buffer.from(row.replacement) : Buffer.from(row.bytesHex, "hex");
    if (row.kind === "valid-wasm") assert.ok(new WebAssembly.Module(payload) instanceof WebAssembly.Module);
    if (row.kind === "source-javascript") assert.doesNotThrow(() => new Function(payload.toString()));
    await writeFile(join(folder, path), payload);
    try {
      await verifyPreviewDecoders(folder);
      actual.push("accepted");
    } catch (error) {
      actual.push(error.message.split(":")[0]);
    } finally { await writeFile(join(folder, path), bytes.get(path)); }
  }
  assert.deepEqual(actual, custodyCases.map(row => row.expected));
  console.log(`Verified ${decoderPaths.length} admitted outputs and refused all three decoder substitutions.`);
} finally {
  await rm(folder, { recursive: true, force: true });
}
