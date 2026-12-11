import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile, readdir } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const workspace = process.cwd();
const load = path => import(pathToFileURL(resolve(workspace, path)).href);
const repo = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const cut = repo + "/🎛️commands/🛠️dev/📸️cut";
const { captureCheckoutSnapshotV1, checkoutSnapshotProtocolV1 } = await load("🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts");
const { playgroundSourceEntriesV1 } = await load(cut + "/🔤️entries/🟦️.ts");
const { isJavascriptDependencyStageLinkV1 } = await load(cut + "/🔗️dependency-stage/🟦️.ts");
const { repositoryCachePartitionRootDataV1 } = await load(repo + "/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts");
const path = join(dirname(fileURLToPath(import.meta.url)), "bim-replacement-source-pins.json");
const pins = JSON.parse(await readFile(path, "utf8"));
const assertPins = async root => {
  for (const [file, digest] of pins) {
    const actual = createHash("sha256").update(await readFile(join(root, file))).digest("hex");
    assert.equal(actual, digest, "Source digest drift at " + file);
  }
};

await assertPins(workspace);
const controller = new AbortController();
const interrupt = () => controller.abort(new Error("Snapshot capture interrupted"));
process.once("SIGINT", interrupt);
process.once("SIGTERM", interrupt);
try {
  const protocol = checkoutSnapshotProtocolV1();
  const dependencies = repositoryCachePartitionRootDataV1(workspace, "dependencies");
  const entries = playgroundSourceEntriesV1(await readdir(workspace), new Set(protocol.excludeRootEntries));
  const result = await captureCheckoutSnapshotV1({
    workspace,
    entries,
    churn: "tolerant",
    omitGeneratedOutputLinks: true,
    omitGeneratedDependencyBindingLink: file => isJavascriptDependencyStageLinkV1(workspace, dependencies, file),
    signal: controller.signal,
  });
  await assertPins(result.root);
  console.log(JSON.stringify({ root: result.root, digest: result.digest, pins: pins.length }));
} finally {
  process.removeListener("SIGINT", interrupt);
  process.removeListener("SIGTERM", interrupt);
}
