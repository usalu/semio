/** 🧹️ Retires idle snapshot lanes of the named scratch checkout while its host volume is short on space. */
import { statfsSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [scratchArgument, targetArgument] = process.argv.slice(2);
const targetGiB = Number(targetArgument);
if (!scratchArgument || !Number.isSafeInteger(targetGiB) || targetGiB < 1) {
  throw new Error("Usage: reclaim-scratch-snapshots.ts <scratch checkout> <target free GiB>");
}
const live = process.cwd(), scratch = resolve(scratchArgument);
if (scratch === live) throw new Error("Choose the retired scratch checkout explicitly");
const library = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/";
const load = (path: string) => import(pathToFileURL(resolve(live, library + path)).href);
const { snapshotBaseV1, snapshotPruneBackingV1 } = await load("🏗️build/📸️snapshot/🪨️lane-store/🟦️.ts");
const { cacheLedgerV1 } = await load("⚡️caching/💾️storage/🧾️ledger/🟦️.ts");
const environment = { ...process.env, SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT: scratch };
const base: string = await snapshotBaseV1(scratch, environment);
const liveBase: string = await snapshotBaseV1(live, process.env);
if (base === liveBase) throw new Error("The scratch checkout shares the active snapshot lane base");
const quietMs: number | undefined = cacheLedgerV1().areas.find((area: { id: string }) => area.id === "source-snapshots")?.collect?.quietMs;
if (quietMs === undefined) throw new Error("Snapshot retention policy is unavailable");
const availableBytes = () => {
  const { bsize, bavail } = statfsSync(scratch);
  return bsize * bavail;
};
const controller = new AbortController();
const stop = () => controller.abort(new Error("Snapshot maintenance cancelled"));
process.once("SIGINT", stop);
process.once("SIGTERM", stop);
try {
  const before = availableBytes();
  const retired = await snapshotPruneBackingV1(base, scratch, Date.now(), {
    quietMs, targetAvailableBytes: targetGiB * 2 ** 30, availableBytes,
  }, { signal: controller.signal, progress: (name: string) => console.log(`Checking idle snapshot ${name}`) });
  console.log(JSON.stringify({ scratch, before, after: availableBytes(), retired }));
} finally {
  process.off("SIGINT", stop);
  process.off("SIGTERM", stop);
}
