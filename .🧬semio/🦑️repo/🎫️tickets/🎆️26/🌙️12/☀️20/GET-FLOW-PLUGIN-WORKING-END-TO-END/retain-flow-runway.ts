import { resolve } from "node:path";
import { setTimeout } from "node:timers/promises";

const [source, digest, cache, lane, workspace, crateKey, origin, session, agent, hold] = process.argv.slice(2);
if (!source || !/^[a-f0-9]{64}$/.test(digest ?? "") || !cache || !lane || !workspace || !crateKey || !origin || !session || !agent || !hold) {
  throw Error("Exact Flow source and previously observed lane owner are required");
}
const snapshotModule = resolve("🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts");
const laneModule = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts");
const { withExistingCheckoutSnapshotV1 } = await import(snapshotModule);
const { extendGuardedLaneRestartHoldV1 } = await import(laneModule);
const controller = new AbortController();
for (const name of ["SIGINT", "SIGTERM"] as const) process.once(name, () => controller.abort());
await withExistingCheckoutSnapshotV1(process.cwd(), source, controller.signal, async snapshot => {
  if (snapshot.digest !== digest) throw Error("Flow checkout digest changed");
  console.log(`Retained Flow checkout ${snapshot.digest}`);
  const deadline = extendGuardedLaneRestartHoldV1(cache, lane, {
    workspace, crateKey, origin, session, agent, snapshotRoot: snapshot.root, holdUntilMs: Number(hold)
  }, Date.now());
  if (deadline === undefined) throw Error("Warm lane no longer matches the unexpired idle owner");
  console.log(`Retained Flow lane ${lane} through ${new Date(deadline).toISOString()}`);
  await setTimeout(1_800_000, undefined, { signal: controller.signal }).catch(error => {
    if (!controller.signal.aborted) throw error;
  });
});
