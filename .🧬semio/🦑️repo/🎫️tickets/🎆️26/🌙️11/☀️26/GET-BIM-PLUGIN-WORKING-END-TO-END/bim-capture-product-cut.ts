/** 🧬️ Captures and holds the exact playground source scope through the checkout owner. */

import { readdir } from "node:fs/promises";
import {
  captureCheckoutSnapshotV1,
  checkoutSnapshotProtocolV1,
  withExistingCheckoutSnapshotV1,
} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { repositoryCachePartitionRootDataV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";
import { isJavascriptDependencyStageLinkV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🔗️dependency-stage/🟦️.ts";
import { playgroundSourceEntriesV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🔤️entries/🟦️.ts";

const workspace = process.cwd();
const controller = new AbortController();
const { signal } = controller;
process.once("SIGINT", () => controller.abort());
process.once("SIGTERM", () => controller.abort());
const entries = playgroundSourceEntriesV1(await readdir(workspace), new Set(checkoutSnapshotProtocolV1().excludeRootEntries));
const dependencyRoot = repositoryCachePartitionRootDataV1(workspace, "dependencies");
let lastProgress = 0;
const cut = await captureCheckoutSnapshotV1({
  workspace,
  entries,
  churn: "tolerant",
  omitGeneratedOutputs: true,
  omitGeneratedDependencyBindingLink: path => isJavascriptDependencyStageLinkV1(workspace, dependencyRoot, path),
  signal,
  onEvent: message => console.log(JSON.stringify({ status: "settling", message })),
  onProgress: progress => {
    signal.throwIfAborted();
    const now = Date.now();
    if (now - lastProgress < 15000) return;
    lastProgress = now;
    console.log(JSON.stringify({ status: "capturing", progress }));
  },
});

await withExistingCheckoutSnapshotV1(workspace, cut.root, signal, async held => {
  console.log(JSON.stringify({ status: "held", sourceRoot: held.root, digest: held.digest, pid: process.pid }));
  await new Promise<void>(finish => {
    const timeout = setTimeout(finish, 6 * 60 * 60 * 1000);
    signal.addEventListener("abort", () => {
      clearTimeout(timeout);
      finish();
    }, { once: true });
  });
});
