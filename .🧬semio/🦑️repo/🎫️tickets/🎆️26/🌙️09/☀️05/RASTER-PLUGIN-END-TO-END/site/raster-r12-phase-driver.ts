/** 🔬️ Runs exactly one bounded R12 Flatten/Merge pair after checking every published file. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { lstat, readFile, readdir, realpath } from "node:fs/promises";
import { isAbsolute, relative, resolve, sep } from "node:path";

const RECEIPT_SHA256 = "0f2414c33d07274a7bb36d866bc4d5fcb134a016b418fb16f0e22ee56d5d18d9";
const ENTRY_SHA256 = "7105d0ef093a830d9b9f9f08e86511e8c80b2f105f6a73b7938c948a6f0b4634";
const WASM_SHA256 = "1b90843317371ed76902a5536314c2768ad466828cc8c88012db6d13e0d6897b";
const extras = new Map([
  ["CNAME", { bytes: 20, sha256: "8c0e147716771eec0e2cca20e44ae986d7279a4cd9778d22f861ea4fa94589c7" }],
  ["README.md", { bytes: 81, sha256: "c9d0d93a9664cd474e695f75e13d387a37f23fc84c3d7268b35a5a32fc76ad69" }],
]);

async function hashFile(file: string): Promise<string> {
  const hash = createHash("sha256");
  for await (const chunk of createReadStream(file, { highWaterMark: 256 * 1024 })) hash.update(chunk);
  return hash.digest("hex");
}

/** 🛡️ Checks the receipt and every file it names, with bounded count and bytes. */
export async function verifyRasterR12SiteV1(site: string): Promise<void> {
  const root = await realpath(site);
  const receiptPath = resolve(root, ".static-site.json");
  assert.equal(await hashFile(receiptPath), RECEIPT_SHA256, "The R12 site receipt changed");
  const receipt = JSON.parse(await readFile(receiptPath, "utf8")) as { files: { path: string; bytes: number; sha256: string }[] };
  assert.equal(receipt.files.length, 207);
  const expected = new Map(receipt.files.map(file => [file.path, { bytes: file.bytes, sha256: file.sha256 }]));
  assert.equal(expected.size, 207, "Receipt paths must be unique");
  for (const [name, data] of extras) { assert.ok(!expected.has(name)); expected.set(name, data); }
  const seen = new Set<string>();
  let total = 0;
  async function walk(folder: string, prefix = ""): Promise<void> {
    for (const entry of await readdir(folder, { withFileTypes: true })) {
      if (!prefix && entry.name === ".git") continue;
      const name = prefix ? prefix + "/" + entry.name : entry.name;
      if (name === ".static-site.json") continue;
      const file = resolve(folder, entry.name);
      if (entry.isDirectory()) { await walk(file, name); continue; }
      assert.ok(entry.isFile(), "Site entries must be regular files");
      const item = expected.get(name);
      assert.ok(item, "Unexpected publication file: " + name);
      const path = await realpath(file);
      const within = relative(root, path);
      assert.ok(within !== "" && !within.startsWith(".." + sep) && !isAbsolute(within));
      const stat = await lstat(file);
      assert.equal(stat.size, item.bytes, name + " size changed");
      total += stat.size;
      assert.ok(total <= 80_000_000, "Publication exceeds its fixed size bound");
      assert.equal(await hashFile(file), item.sha256, name + " digest changed");
      seen.add(name);
    }
  }
  await walk(root);
  assert.equal(seen.size, expected.size, "A publication file is missing");
  assert.equal(total + (await lstat(receiptPath)).size, 73_908_102);
  assert.equal(expected.get("index.html")?.sha256, ENTRY_SHA256);
  console.log("RASTER_R12_IDENTITY_V1 " + JSON.stringify({ receiptSha256: RECEIPT_SHA256, entrySha256: ENTRY_SHA256, nativeWasmProvenanceSha256: WASM_SHA256, files: 210, bytes: 73_908_102 }));
}

if (import.meta.main) {
  const args = process.argv.slice(2);
  const verifyOnly = args[0] === "--verify-only";
  if (verifyOnly) args.shift();
  assert.equal(args.length, 1, "Pass the exact R12 site directory, optionally after --verify-only");
  const site = resolve(args[0]!);
  await verifyRasterR12SiteV1(site);
  if (!verifyOnly) {
    for (const key of Object.keys(process.env)) if (key.startsWith("RASTER_")) delete process.env[key];
    process.env.RASTER_EDIT_PHASES = "1";
    process.env.RASTER_CHROMIUM_HEAP_MIB = "512";
    process.env.RASTER_PROOF_TIME_SCALE = "1";
    const { verifyRasterScenarios } = await import("./raster-release-browser.ts");
    let failure: unknown;
    try { await verifyRasterScenarios(site, /^(Flatten Image|Merge Down)$/u, 1, AbortSignal.timeout(900_000)); }
    catch (error) { failure = error; }
    try { await verifyRasterR12SiteV1(site); }
    catch (error) { if (failure) throw new AggregateError([failure, error], "The benchmark and artifact verification failed"); throw error; }
    if (failure) throw failure;
  }
}
