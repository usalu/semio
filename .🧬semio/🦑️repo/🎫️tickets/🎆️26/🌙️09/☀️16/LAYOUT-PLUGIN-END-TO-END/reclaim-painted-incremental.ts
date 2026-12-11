/** 🧹️ Runs the repository's existing lock-aware incremental collector on the failed painted test lane. */
import assert from "node:assert/strict";
import { readFileSync, statfsSync } from "node:fs";
import { join, relative, resolve, sep } from "node:path";
import { collectIncrementalV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🌱️incremental/🟦️.ts";
import { tryClaimRustImageReclaimV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/♻️auto-reclaim/🟦️.ts";
import { compilerActiveAboveV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🛡️compilers/🟦️.ts";

const [mode] = process.argv.slice(2);
assert.ok(mode === "plan" || mode === "apply");
const ticket = import.meta.dirname;
const root = resolve(ticket, "../../../../../../..");
const store = join(root, ".cache/b/r/m");
const unit = join(store, "u");
const lane = join(unit, "l/pbf5f4");
const sourceLog = readFileSync(join(ticket, "🗑️generated/viewer-painted-governed-rebuild.log"), "utf8");
assert.match(sourceLog, /\bpbf5f4 \(new\)/);
assert.match(sourceLog, /No space left on device/);
assert.match(sourceLog, /\/pbf5f4\/debug\/build\/skrifa/);
const selected = (path: string) => {
  const within = relative(lane, path);
  return Boolean(within) && !within.startsWith(".." + sep) && !within.startsWith("..") && !resolve(lane, within).startsWith(lane + sep + "..");
};
const controller = new AbortController();
const cancel = () => controller.abort();
process.once("SIGINT", cancel);
process.once("SIGTERM", cancel);
const after = Date.now() + 60000;
let claim;
try {
  while (!(claim = tryClaimRustImageReclaimV1(unit))) {
    controller.signal.throwIfAborted();
    if (Date.now() >= after) throw Error("The shared Rust-image reclaim owner is still active");
    await Bun.sleep(2000);
  }
  const stat = (path: string) => {
    const row = statfsSync(path);
    return { available: row.bavail * row.bsize, capacity: row.blocks * row.bsize };
  };
  const hostBefore = stat(root), before = stat(unit);
  const desired = 8 * 1024 ** 3;
  const report = await collectIncrementalV1(store, {
    dryRun: mode === "plan",
    volumeBytes: before.capacity,
    needBytes: () => desired,
    satisfied: () => stat(unit).available - before.available >= desired,
    compilerActive: path => !selected(path) || compilerActiveAboveV1(store, path),
    signal: controller.signal,
  });
  assert.ok(report.removed.every(row => selected(row.path)), "Collector selected an unrelated lane");
  console.log(JSON.stringify({ mode, lane, total: report.total, selected: report.removed.length, allocated: report.freedBytes, imageFreeBefore: before.available, imageFreeAfter: stat(unit).available, hostFreeBefore: hostBefore.available, hostFreeAfter: stat(root).available }));
} finally {
  claim?.release();
  process.off("SIGINT", cancel);
  process.off("SIGTERM", cancel);
}
