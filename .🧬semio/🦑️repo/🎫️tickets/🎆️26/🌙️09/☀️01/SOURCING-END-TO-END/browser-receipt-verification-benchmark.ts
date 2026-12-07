import { strict as assert } from "node:assert";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
const os = resolve("🧰️framework/🛍️products/💻️os/🔨️modules");
const plugin = join(os, "🔌️plugin");
const bundle = join(plugin, "🌐️browser-bundle");
const { browserProductRootsV1 } = await import(join(os, "🧑‍💻dev/♻️activation/📂️paths/🟦️.ts"));
const { artifactFiles } = await import(join(bundle, "📦️distribution/📋️inventory/🟦️.ts"));
const { verifyBrowserReceiptV1, verifyInspectedBrowserReceiptV1, captureBrowserReceiptV1 } = await import(join(bundle, "🏗️materialization/🧾️browser-receipt/🟦️.ts"));
const root = browserProductRootsV1(process.cwd(), "prototype").modules, module = "🪵️sourcing";
const manifest = await readFile(join(root, ".r", module, "receipt.json"), "utf8");
const receipt = JSON.parse(manifest), identity = receipt.identity;
assert.equal(identity.plugin, "sourcing");
assert.equal(identity.profile, "prototype");
assert.equal(identity.sourceCutDigest, null);
const files = artifactFiles(join(root, module));
files.delete(".semio-artifact.json");
const observed = await captureBrowserReceiptV1(files, identity);
const hashes = Object.fromEntries(observed.files.map((file: { path: string; sha256: string }) => [file.path, file.sha256]));
const extents = Object.fromEntries(observed.files.map((file: { path: string; bytes: number }) => [file.path, file.bytes]));
const names = [...files.keys()];
const full = () => verifyBrowserReceiptV1(files, receipt, identity);
const compare = async () => verifyInspectedBrowserReceiptV1(names, hashes, extents, receipt, identity);
const samples: { name: string; wallMs: number; cpuMs: number }[] = [];
for (let index = 0; index < 5; index++) {
  for (const [name, run] of index % 2 === 0 ? [["full", full], ["compare", compare]] as const : [["compare", compare], ["full", full]] as const) {
    const start = performance.now(), cpuStart = process.cpuUsage(), result = await run();
    const wallMs = performance.now() - start, cpu = process.cpuUsage(cpuStart);
    assert.equal(result, true);
    samples.push({ name, wallMs, cpuMs: (cpu.user + cpu.system) / 1000 });
  }
}
assert.equal(await readFile(join(root, ".r", module, "receipt.json"), "utf8"), manifest);
console.log(JSON.stringify({ files: names.length, bytes: Object.values(extents).reduce((left, right) => left + right, 0), samples }));
