import { resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";

const [root, digest] = process.argv.slice(2);
if (!root || !/^[a-f0-9]{64}$/.test(digest ?? "")) throw new Error("Provide an exact retained snapshot root and digest");
const { withExistingCheckoutSnapshotV1 } = await import(resolve(process.cwd(), "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts"));
const stop = new AbortController();
const interrupt = () => stop.abort();
process.once("SIGINT", interrupt);
process.once("SIGTERM", interrupt);
try {
  await withExistingCheckoutSnapshotV1(process.cwd(), root, stop.signal, async snapshot => {
    if (snapshot.digest !== digest) throw new Error("Retained snapshot identity changed");
    console.log(`Held preview snapshot ${snapshot.digest} at ${snapshot.root}`);
    await delay(35 * 60 * 1000, undefined, { signal: stop.signal });
  });
} catch (error) {
  if (!stop.signal.aborted) throw error;
} finally {
  process.removeListener("SIGINT", interrupt);
  process.removeListener("SIGTERM", interrupt);
}
