import { readdir } from "node:fs/promises";
import {
  checkoutSnapshotProtocolV1,
  requireCheckoutSnapshotRootV1,
  verifyCheckoutSnapshotV1,
  withExistingCheckoutSnapshotV1,
} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { repositoryCachePartitionRootDataV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";
import { retainedRootDependencyBindingV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🔗️dependency-stage/🟦️.ts";
import { playgroundRetainedEntriesMatchV1, playgroundSourceEntriesV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🔤️entries/🟦️.ts";

const [root, digest] = process.argv.slice(2);
if (!root || !/^[a-f0-9]{64}$/u.test(digest ?? "")) throw Error("Exact replay root and full digest required");
const workspace = process.cwd();
const protocol = checkoutSnapshotProtocolV1();
const excluded = new Set(protocol.excludeRootEntries);
const closure = new Set<string>(protocol.closureRootEntries);
const dependencyRoot = repositoryCachePartitionRootDataV1(workspace, "dependencies");
const binding = () => retainedRootDependencyBindingV1(workspace, dependencyRoot, root);
const controller = new AbortController();
const finish = () => controller.abort();
process.once("SIGINT", finish);
process.once("SIGTERM", finish);
const deadline = setTimeout(finish, 11 * 60 * 1000);
try {
  await withExistingCheckoutSnapshotV1(workspace, root, controller.signal, async snapshot => {
    const proof = await requireCheckoutSnapshotRootV1(root, workspace);
    if (snapshot.digest !== digest || proof.digest !== digest) throw Error("Retained browser cut digest differs");
    const live = playgroundSourceEntriesV1(await readdir(workspace), excluded);
    const held = playgroundSourceEntriesV1(await readdir(root), excluded, new Set([protocol.receiptName, protocol.rowsName]));
    const hasBinding = binding();
    if (!playgroundRetainedEntriesMatchV1(live, held, closure, hasBinding)) throw Error("Retained browser root membership differs");
    console.log(JSON.stringify({ root, digest, binding: hasBinding, expectedFiles: proof.files }));
    let lastPrinted = 0;
    const verified = await verifyCheckoutSnapshotV1(root, {
      strictLinks: true,
      signal: controller.signal,
      onProgress(files) {
        if (files - lastPrinted < 10_000) return;
        lastPrinted = files;
        console.log(JSON.stringify({ files }));
      },
    });
    console.log(JSON.stringify({
      digest: verified.digest,
      contentMatches: verified.ok,
      changes: verified.changed.length,
      extra: verified.extra.length,
      firstChanges: verified.changed.slice(0, 5),
      firstExtra: verified.extra.slice(0, 5),
    }));
    if (!verified.ok || verified.extra.length || verified.digest !== digest || (hasBinding && !binding())) {
      throw Error("Retained browser cut failed strict verification");
    }
  });
} finally {
  clearTimeout(deadline);
  process.removeListener("SIGINT", finish);
  process.removeListener("SIGTERM", finish);
}
