import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { createHash } from "node:crypto";
import { verifyCatalogue } from "./pages-smoke.mjs";
import { productionCatalogue } from "./stage-pages.mjs";
import channel from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔖️channel-version/📌️pin/🔣️.json" with { type: "json" };
import fixture from "./pages-catalogue-gate.json" with { type: "json" };

const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
await mkdir(generated, { recursive: true });
const folder = await mkdtemp(join(generated, "catalogue-gate-"));
const site = "0123456789abcdef";
const digest = value => createHash("sha256").update(value).digest("hex");
const publishing = new Map([
  ["index.html", `<link rel="canonical" href="https://sourcing.semio-tech.com/"><meta name="semio-site" content="${site}">`],
  ["404.html", ""],
  [".nojekyll", ""],
]);
const encodeReceipt = value => JSON.stringify(value, null, 2) + "\n";
const root = "🔌️plugin-modules/🪵️sourcing";
const proof = (id, role) => {
  const descriptor = { role, manifest: { pluginId: id }, packageId: "semio:" + id, executionProtocol: { appChannelVersion: channel.channelVersion } };
  const pack = "packed semantics for " + id;
  const receipt = {
    schema: "semio.plugin.component-receipt/v1", pluginId: id, packageId: descriptor.packageId, profile: "release", target: "wasm32-wasip2",
    wasmSha256: digest("component-" + id), wasmBytes: 42, semanticDescriptorSha256: digest(pack),
    toolchain: "rustc 1.99.0-nightly (9f36de775bc636c8e88c31a173c2bcb6995956a0)", sourceTreeDigest: "a".repeat(64), provenanceSha256: "b".repeat(64),
  };
  return [["🌉️bridge.js", "export {}"], ["core.wasm", ""], ["🔣️.json", JSON.stringify(descriptor)], ["🛂️.descriptor.semio", pack], ["🧾️receipt.json", encodeReceipt(receipt)]];
};
const write = async (path, contents) => {
  const file = join(folder, path);
  await mkdir(dirname(file), { recursive: true });
  await writeFile(file, contents);
};
try {
  for (const [part, contents] of proof("sourcing", "plugin")) publishing.set(`${root}/${part}`, contents);
  for (const id of productionCatalogue) {
    for (const [part, contents] of proof("sourcing-module-" + id, "extension")) publishing.set(`🧩️extension-modules/🪵️sourcing-module-${id}/${part}`, contents);
  }
  for (const [path, contents] of publishing) await write(path, contents);
  const files = Array.from(publishing, ([path, contents]) => ({ path, bytes: Buffer.byteLength(contents), sha256: digest(contents) }));
  await write("semio-site.json", JSON.stringify({ version: 1, site, bytes: files.reduce((total, file) => total + file.bytes, 0), files }));
  assert.deepEqual(await verifyCatalogue(folder), productionCatalogue);
  for (const row of fixture.refusals) {
    const path = `${root}/${row.file}`;
    const before = publishing.get(path);
    const value = row.update === "foreign-pack" ? null : JSON.parse(before);
    if (row.update === "older-channel") value.executionProtocol.appChannelVersion--;
    if (row.update === "wrong-role") value.role = "extension";
    if (row.update === "foreign-receipt") value.pluginId = "other";
    if (row.update === "malformed-receipt") value.wasmBytes = 0;
    await write(path, row.update === "foreign-pack" ? "unrelated semantic pack" : row.file === "🧾️receipt.json" ? encodeReceipt(value) : JSON.stringify(value));
    await assert.rejects(verifyCatalogue(folder), new RegExp(row.error, "u"));
    await write(path, before);
  }
} finally { await rm(folder, { recursive: true, force: true }); }
