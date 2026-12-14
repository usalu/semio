import assert from "node:assert/strict";
import { once } from "node:events";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { withAcceptanceSourceCutV1 } from "./bim-acceptance-runner.mjs";

const [duration, ...cuts] = process.argv.slice(2);
const minutes = Number(duration);
assert.ok(Number.isInteger(minutes) && minutes > 0 && minutes <= 360);
assert.ok(cuts.length > 0 && cuts.length % 2 === 0);
const deadline = new AbortController();
const work = new AbortController();
const stop = () => deadline.abort();
const expires = setTimeout(stop, minutes * 60_000);
const done = once(deadline.signal, "abort");
process.once("SIGTERM", stop);
process.once("SIGINT", stop);
deadline.signal.addEventListener("abort", () => work.abort(), { once: true });
const workspace = process.cwd();
try {
  const snapshot = await import(pathToFileURL(resolve(workspace, "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts")).href);
  const admit = async offset => {
    if (offset >= cuts.length) {
      console.log(JSON.stringify({status:"all cuts held",cuts:cuts.length / 2,minutes,pid:process.pid}));
      await done;
      return;
    }
    const [root,digest] = cuts.slice(offset,offset+2);
    assert.match(digest, /^[a-f0-9]{64}$/u);
    await withAcceptanceSourceCutV1(workspace, root, digest, work.signal, snapshot.withExistingCheckoutSnapshotV1, () => admit(offset+2));
  };
  await admit(0);
} catch (error) {
  if (error !== work.signal.reason) throw error;
} finally {
  clearTimeout(expires);
  process.removeListener("SIGTERM", stop);
  process.removeListener("SIGINT", stop);
}
