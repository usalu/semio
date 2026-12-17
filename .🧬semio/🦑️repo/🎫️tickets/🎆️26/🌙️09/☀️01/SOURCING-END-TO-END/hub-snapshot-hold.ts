import { resolve } from "node:path";
const root = resolve(import.meta.dir, "../../../../../../..");
const { checkoutSnapshotBaseV1, checkoutSnapshotIdV1, withExistingCheckoutSnapshotV1 } = await import(resolve(root, "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts"));
const digest = process.argv[2];
if (!/^[0-9a-f]{64}$/.test(digest ?? "")) throw Error("Exact digest required");
const signal = new AbortController();
process.once("SIGINT", () => signal.abort()); process.once("SIGTERM", () => signal.abort());
await withExistingCheckoutSnapshotV1(root, resolve(checkoutSnapshotBaseV1(root), checkoutSnapshotIdV1(digest)), signal.signal, async (snapshot) => {
  if (snapshot.digest !== digest) throw Error("Snapshot digest mismatch");
  console.log("Exact Hub snapshot held");
  const keepAlive = setInterval(() => {}, 60_000);
  try {
    await new Promise<void>((done) => signal.signal.addEventListener("abort", () => done(), { once: true }));
  } finally {
    clearInterval(keepAlive);
  }
});
