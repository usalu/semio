/** 🧬️ Verifies that the Pages package carries the approved fresh Layout guest and source witnesses. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { readFile, readdir } from "node:fs/promises";
import { join } from "node:path";
import { createGunzip } from "node:zlib";

const [site, managed, cut] = process.argv.slice(2);
assert.ok(site && managed && cut, "Pass the packaged site, managed Layout module, and approved source root");
const packaged = join(site, "🔌️plugin-modules", "📏️layout");

async function digest(path, compressed = false) {
  const input = createReadStream(path);
  const bytes = compressed ? input.pipe(createGunzip()) : input;
  const hash = createHash("sha256");
  for await (const chunk of bytes) hash.update(chunk);
  return hash.digest("hex");
}

for (const name of ["🧾️receipt.json", "🧾️sources.json", "🧾️transpile.json", "🛂️.descriptor.semio", "🔣️.json"]) {
  assert.equal(await digest(join(packaged, name)), await digest(join(managed, name)), name);
}
const descriptor = JSON.parse(await readFile(join(packaged, "🔣️.json"), "utf8"));
const pinPath = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔖️channel-version/📌️pin/🔣️.json";
const { channelVersion } = JSON.parse(await readFile(join(cut, pinPath), "utf8"));
assert.equal(descriptor.executionProtocol.appChannelVersion, channelVersion, "Layout guest app channel must match the pinned source");
const receipt = JSON.parse(await readFile(join(packaged, "🧾️receipt.json"), "utf8"));
const sources = JSON.parse(await readFile(join(packaged, "🧾️sources.json"), "utf8"));
const transpile = JSON.parse(await readFile(join(packaged, "🧾️transpile.json"), "utf8"));
assert.equal(receipt.pluginId, "layout");
assert.equal(receipt.profile, "release");
assert.equal(receipt.wasmSha256, transpile.rawComponentSha256);
assert.equal(receipt.sourceTreeDigest, sources.sourceTreeDigest);
assert.equal(receipt.sourceTreeDigest, createHash("sha256").update(JSON.stringify(sources.rows)).digest("hex"));
assert.equal(receipt.semanticDescriptorSha256, await digest(join(packaged, "🛂️.descriptor.semio")));
assert.equal(transpile.componentReceiptSha256, await digest(join(packaged, "🧾️receipt.json")));

const rows = new Map(sources.rows);
assert.equal(rows.size, sources.rows.length);
const layoutRoot = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any";
const additions = [
  "🖼️assets/📄️blank/🗣️.dsl.semio",
  "✏️editor/🎮️commands/📐️align-selection/🦀️.rs",
  "✏️editor/🎮️commands/📑️set-active-page/🦀️.rs",
  "✏️editor/⚙️engine/🎬️scene/🖼️canvas-layers/🦀️.rs",
  "✏️editor/🧱️create-layout-app/🦀️.rs",
];
for (const name of additions) {
  const path = layoutRoot + "/" + name;
  assert.equal(rows.get(path), await digest(join(cut, path)), "Approved source witness: " + name);
}

const cores = (await readdir(managed)).filter(name => /\.core\d*\.wasm$/.test(name)).sort();
assert.ok(cores.length >= 1);
const packagedCores = (await readdir(packaged)).filter(name => /\.core\d*\.wasm\.gz\.bin$/.test(name)).sort();
assert.deepEqual(packagedCores, cores.map(name => name + ".gz.bin"));
for (const core of cores) assert.equal(await digest(join(packaged, core + ".gz.bin"), true), await digest(join(managed, core)), core);
console.log(JSON.stringify({ component: receipt.wasmSha256, descriptor: receipt.semanticDescriptorSha256, channelVersion, sourceWitnesses: additions.length, decodedCores: cores.length }));
