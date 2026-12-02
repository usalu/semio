/** 📸️ Holds one repo-managed source snapshot through both native browser component builds. */
import { existsSync, renameSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const ticket = import.meta.dir;
const root = resolve(ticket, "../../../../../../..");
const generated = join(ticket, "🗑️generated");
const file = join(generated, "acceptance-source.json");
const stop = join(generated, "acceptance-source.STOP");
const engine = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🟦️.ts");
const { snapshotBaseV1, snapshotCaptureV1, snapshotTakeLaneV1 } = await import(pathToFileURL(engine).href);
const base = await snapshotBaseV1(root);
const lease = snapshotTakeLaneV1(base, "process-acceptance-d1201");
const cancellation = new AbortController();
process.on("SIGINT", () => cancellation.abort());
process.on("SIGTERM", () => cancellation.abort());
try {
  const capture = (attempt: number) => snapshotCaptureV1({ root, lane: lease.lane, mode: "root" }, {
    base,
    signal: cancellation.signal,
    beforeRound: (round: number) => console.error(`Capturing source snapshot, attempt ${attempt}, round ${round}`),
  });
  let attempt = 1;
  let receipt = await capture(attempt);
  while (!receipt.consistent) {
    await Bun.sleep(2000);
    cancellation.signal.throwIfAborted();
    receipt = await capture(++attempt);
  }
  cancellation.signal.throwIfAborted();
  const pending = `${file}.${process.pid}.pending`;
  writeFileSync(pending, JSON.stringify(receipt));
  renameSync(pending, file);
  console.log(`Held snapshot ${receipt.digest} with ${receipt.files} files`);
  Bun.gc(true);
  while (!cancellation.signal.aborted && !existsSync(stop)) await Bun.sleep(2000);
} finally {
  lease.release();
}
