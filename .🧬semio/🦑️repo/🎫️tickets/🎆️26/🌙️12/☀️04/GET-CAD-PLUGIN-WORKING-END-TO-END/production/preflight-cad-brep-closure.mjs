/** 🧭 Checks the authored B-rep representation closure before the CAD native compiler starts. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { checkoutSnapshotProvesV1, requireCheckoutSnapshotRootV1 } from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { readRustSourceClosureV1 } from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const [rootArg, expectedDigest, ...extra] = process.argv.slice(2);
assert(rootArg && !extra.length && (rootArg === "." ? !expectedDigest : /^[0-9a-f]{64}$/u.test(expectedDigest ?? "")), "Use either . for live preflight, or a retained snapshot path and its full digest");
const origin = process.cwd();
const root = resolve(origin, rootArg);
const representation = "🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation";
const topology = representation + "/🕸️topology/📦️solid-exchange";
const expected = ["🦀️.rs", "box.rs", "cylinder.rs", "decode.rs", "glb.rs", "sphere.rs"];
const cfg = ['target_arch="wasm32"', 'target_os="wasi"', 'target_env="p2"', 'target_family="wasm"'];
if (expectedDigest) assert.equal((await requireCheckoutSnapshotRootV1(root, origin)).digest, expectedDigest);
const rows = await readRustSourceClosureV1([representation + "/🦀️.rs"], root, cfg, async path => {
  try {
    return await readFile(path);
  } catch (error) {
    if (error.code === "ENOENT") return null;
    throw error;
  }
}, undefined, undefined, false);
const reached = rows.filter(row => row.path.startsWith(topology + "/"));
for (const name of expected) assert(reached.some(row => row.path === topology + "/" + name), "Required solid exchange source absent: " + name);
if (expectedDigest) {
  const proof = await checkoutSnapshotProvesV1(root, rows.map(row => [row.path, row.digest]));
  assert.equal(proof.proved, rows.length, JSON.stringify(proof));
}
console.log(JSON.stringify({ root, snapshotDigest: expectedDigest ?? null, files: rows.length, solidExchange: reached.map(row => [row.path.slice(topology.length + 1), row.digest]) }));
