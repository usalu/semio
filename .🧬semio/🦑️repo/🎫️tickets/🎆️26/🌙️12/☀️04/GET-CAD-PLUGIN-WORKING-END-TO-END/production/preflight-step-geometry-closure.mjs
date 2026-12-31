/** 📐 Verifies the STEP geometry WASI crate using the native source-admission counter. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { checkoutSnapshotProvesV1, requireCheckoutSnapshotRootV1 } from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const [rootArg, digest, ...extra] = process.argv.slice(2);
assert(rootArg && !extra.length && (rootArg === "." ? !digest : /^[0-9a-f]{64}$/u.test(digest ?? "")), "Use either . for live preflight, or a retained snapshot path and its full digest");
const origin = process.cwd();
const root = resolve(origin, rootArg);
const geometry = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/🧱️base/🚪️io/📐️geometry";
const entry = geometry + "/📦️packages/🦀️rust/🦀️.rs";
const headerPath = geometry + "/📝️retained-write/header.step";
const cfg = ['target_arch="wasm32"', 'target_os="wasi"', 'target_env="p2"', 'target_family="wasm"'];
if (digest) assert.equal((await requireCheckoutSnapshotRootV1(root, origin)).digest, digest);
const rows = await readRustSourceClosureV1([entry], root, cfg, async path => {
  try { return await readFile(path); }
  catch (error) { if (error.code === "ENOENT") return null; throw error; }
}, undefined, undefined, false);
const counts = rustSourceCountsV1(rows);
assert.ok(counts.lines <= 3950, `STEP geometry needs headroom below the 4000 active-line ceiling (observed ${counts.lines})`);
const header = rows.find(row => row.path === headerPath && row.kind === "embedded");
assert.ok(header, "STEP writer must reach its header as embedded data");
if (digest) {
  const proof = await checkoutSnapshotProvesV1(root, rows.map(row => [row.path, row.digest]));
  assert.equal(proof.proved, rows.length, JSON.stringify(proof));
}
console.log(JSON.stringify({ root, snapshotDigest: digest ?? null, ...counts, header: { path: header.path, digest: header.digest, bytes: header.bytes } }));
