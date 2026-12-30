/** 🔍️ Confirms the Layout browser release is bound to the reviewed source cut. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { readFile, stat } from "node:fs/promises";
import { join } from "node:path";

const [snapshot, ...runtimeSources] = process.argv.slice(2);
assert(snapshot, "A reviewed repository source cut is required");
const output = ".cache/b/p/m/browser/release/modules/📏️layout";
const artifact = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any";
const committed = "🌎️hub/🧩️compositions/📏️layout/🧩️component/🛂️.descriptor.semio";
const readJson = async (name) => JSON.parse(await readFile(join(output, name), "utf8"));
const sha256 = async (path) => {
  const hash = createHash("sha256");
  for await (const chunk of createReadStream(path)) hash.update(chunk);
  return hash.digest("hex");
};

const [receipt, sources, transpile, projection] = await Promise.all([
  readJson("🧾️receipt.json"),
  readJson("🧾️sources.json"),
  readJson("🧾️transpile.json"),
  readJson("🔣️.json"),
]);
assert.equal(receipt.pluginId, "layout");
assert.equal(receipt.profile, "release");
assert.equal(receipt.target, "wasm32-wasip2");
assert.notEqual(receipt.wasmSha256, "378ffe1e59648e3b29518a5bcb7b77eb543e05bc3515ba99ce2e31fbb78cab92", "The previously staged guest cannot pass release verification");
assert.equal(receipt.sourceTreeDigest, sources.sourceTreeDigest);
assert.equal(receipt.wasmSha256, transpile.rawComponentSha256);
assert.equal(transpile.componentReceiptSha256, await sha256(join(output, "🧾️receipt.json")));
assert.equal(receipt.semanticDescriptorSha256, await sha256(join(output, "🛂️.descriptor.semio")));
assert.equal(receipt.semanticDescriptorSha256, await sha256(committed), "The tracked descriptor must match its component");
const rows = new Map(sources.rows);
const reviewedSources = [
  "✏️editor/🧱️create-layout-app/🦀️.rs",
  "✏️editor/🕹️layout-play-app/🦀️.rs",
  "✏️editor/📤️export-tool-job/🧵️retained/🦀️.rs",
  "👁️viewer/🦀️.rs",
];
const sourcePaths = [...reviewedSources.map(source => join(artifact, source)), ...runtimeSources];
for (const path of sourcePaths) {
  assert.equal(rows.get(path), await sha256(join(snapshot, path)), path);
}
const app = projection.manifest.apps.find((candidate) => candidate.appId === "s.layout.layout@1/*#editor" || candidate.id === "s.layout.layout@1/*#editor");
assert(app, "The release descriptor must include the editor");
for (const keys of ["mod+arrowdown", "mod+arrowup"]) {
  assert(app.keybindings.some((binding) => binding.keys.split(",").includes(keys)), keys);
}

console.log(JSON.stringify({
  snapshot,
  receipt,
  sourceFiles: sourcePaths.length,
  browserCoreFiles: await Promise.all(transpile.transpile.files.filter((file) => file.path.endsWith(".wasm")).map(async ({ path }) => {
    const file = join(output, path);
    return { path, sha256: await sha256(file), bytes: (await stat(file)).size };
  })),
}, null, 2));
