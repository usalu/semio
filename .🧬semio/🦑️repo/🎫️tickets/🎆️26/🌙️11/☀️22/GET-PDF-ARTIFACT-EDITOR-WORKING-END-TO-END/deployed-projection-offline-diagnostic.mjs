import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { lstat, readFile, realpath, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { createRequire } from "node:module";
import { makeManifest } from "./offline-manifest.mjs";
import { receiptAliases } from "./offline-receipt-alias.mjs";
import { staticPath } from "./offline-worker-draft.mjs";

const site = "/Users/ueli/Documents/pdf.semio-tech.com";
const generated = new URL("./🗑️generated/", import.meta.url);
const observation = JSON.parse(await readFile(new URL("pages-current-https-rechecked.json", generated), "utf8"));
const root = await lstat(site);
assert.ok(root.isDirectory() && !root.isSymbolicLink() && await realpath(site) === site);
assert.equal(observation.source, "https://pdf.semio-tech.com");
assert.equal(observation.pass, true);
assert.equal(observation.projectedAssets, 241);
assert.deepEqual(observation.failed, []);
const rows = new Map();
for (const row of observation.results) {
  assert.equal(row.pass, true);
  assert.equal(row.actualSha256, row.digest);
  if (rows.has(row.asset)) assert.deepEqual([row.bytes, row.digest], rows.get(row.asset));
  else rows.set(row.asset, [row.bytes, row.digest]);
}
const manifest = await makeManifest(site);
const schema = JSON.parse(await readFile(new URL("./offline-manifest.schema.json", import.meta.url), "utf8"));
const validate = new (createRequire(import.meta.url)("ajv"))({ allErrors: true }).compile(schema);
assert.ok(validate(manifest), JSON.stringify(validate.errors));
const cases = JSON.parse(await readFile(new URL("./offline-worker-cases.json", import.meta.url), "utf8"));
for (const row of cases.paths) assert.equal(staticPath(row.path), row.expected, row.path);
const encode = value => value.split("/").map(encodeURIComponent).join("/");
const observed = url => rows.get(url === "/" ? "index.html" : decodeURIComponent(url.slice(1)));
for (const asset of manifest.assets) {
  assert.ok(staticPath(asset.url), asset.url);
  assert.deepEqual([asset.length, asset.sha256], observed(asset.url), asset.url);
}
const base = "🔌️plugin-modules/📘️stdio-pdf/", receiptPath = base + "🧾️receipt.json";
const bytes = await readFile(join(site, receiptPath));
const receipt = { url: "/" + encode(receiptPath), length: bytes.length, sha256: createHash("sha256").update(bytes).digest("hex") };
assert.deepEqual([receipt.length, receipt.sha256], rows.get(receiptPath));
const prefix = "/" + encode(base), cores = manifest.assets.filter(row => row.url.startsWith(prefix) && /\.core\d*\.wasm\.gz\.bin$/u.test(row.url));
assert.equal(cores.length, 3);
const origin = "https://pdf.semio-tech.com", policy = receiptAliases({ origin, receipt, receiptBytes: bytes, cores });
for (const core of cores) {
  assert.deepEqual(policy.resolve(origin + core.url + "?h=" + policy.componentTag), core);
  for (const suffix of ["", "?h=" + "0".repeat(32), "?h=" + policy.componentTag + "&x=1"]) assert.equal(policy.resolve(origin + core.url + suffix), null);
}
assert.deepEqual(policy.resolve(origin + receipt.url), receipt);
assert.equal(policy.resolve("https://other.invalid" + cores[0].url + "?h=" + policy.componentTag), null);
assert.throws(() => receiptAliases({ origin, receipt: { ...receipt, sha256: "0".repeat(64) }, receiptBytes: bytes, cores }));
assert.deepEqual(await makeManifest(site), manifest);
const after = await lstat(site);
assert.equal(after.dev, root.dev); assert.equal(after.ino, root.ino);
const report = { schema: "semio.pdf.deployed-projection-offline-diagnostic/v1", origin, observation: "pages-current-https-rechecked.json", site, manifest, receipt, cores, componentTag: policy.componentTag };
await writeFile(new URL("deployed-projection-offline-diagnostic-v2.json", generated), JSON.stringify(report, null, 2) + "\n", { flag: "wx" });
console.log(JSON.stringify({ assets: manifest.assets.length, cores: cores.length, generation: manifest.generation, receiptSha256: receipt.sha256 }));
