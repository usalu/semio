/** 🧾️ Retains the exact Layout source cut with the measured compiler scheduling policy. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { withProjectedCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const workspace = process.cwd();
const sourceRoot = "/Users/ueli/.l/3f08/c/a048734100d0";
const sourceDigest = "a048734100d0761677be0cc10bd235056996743a5417eaf48e6c24d27cfb8ed1";
const amendments = [{
  path: "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🦀️.rs",
  before: "4c6bba61c646c3908d0d9d4c61621aa9ff177faa9ce664f9d50631b943aeca21",
  after: "5502e5fb58e3dbe6085f95c6947e960cb90858fa536b6fd0e1d72662c529f8a3",
}];
const resourceSites = process.argv.includes("--resource-sites");
if (resourceSites || process.argv.includes("--producer-custody")) amendments.push({
  path: "🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/📦️packages/🦀️rust/🦀️.rs",
  before: "c56de83d3d289a9ab3d71919da38db0b9a40929c1f1c642f23d8ca36f6544c5f",
  after: "a2dae7648513cbb0ebd2be4b0811a620e8a1f96bae4f03814b38012aae8b8b93",
});
if (process.argv.includes("--producer-custody") && !resourceSites) amendments.push({
  path: "🧰️framework/🔨️modules/🌱️value/✨️derive/🚪️io/📝️text/📸️snapshot/🦀️.rs",
  before: "1fde24ab258b9a0f9e00cf63484d168a03247652eeffa2dcc90df15ee0979f78",
  after: "297a33b134d0c55828865737baa5f604ee568a9963ca15b499ebdb48eaad6648",
});
if (resourceSites) amendments.push(...JSON.parse(await readFile(new URL("./layout-resource-site-projection.json", import.meta.url), "utf8")));
const sha = bytes => createHash("sha256").update(bytes).digest("hex");
const amendmentBytes = new Map(await Promise.all(amendments.map(async ({path, before, after}) => {
  const [held, fixed] = await Promise.all([readFile(resolve(sourceRoot, path)), readFile(resolve(workspace, path))]);
  assert.equal(sha(held), before);
  assert.equal(sha(fixed), after);
  return [path, fixed];
})));

const controller = new AbortController();
const abort = () => controller.abort();
process.once("SIGTERM", abort);
process.once("SIGINT", abort);
try {
  await withProjectedCheckoutSnapshotV1({
    workspace, sourceDigest, signal: controller.signal,
    amendments, amendmentBytes,
  }, async snapshot => {
    console.log("Pinned serial Layout guest " + snapshot.digest + " " + snapshot.root);
    await delay(2_147_483_647, undefined, { signal: controller.signal });
  });
} catch (error) {
  if (!controller.signal.aborted) throw error;
} finally {
  process.off("SIGTERM", abort);
  process.off("SIGINT", abort);
}
