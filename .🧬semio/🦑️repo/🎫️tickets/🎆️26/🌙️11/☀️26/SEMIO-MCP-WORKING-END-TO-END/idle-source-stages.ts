import { statSync, statfsSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const workspace = process.cwd();
const library = resolve(workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const checkout = resolve(workspace, "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts");
const source = path => import(pathToFileURL(path).href);
const { checkoutSnapshotBaseV1 } = await source(checkout);
const { cacheStageFoldersV1, cacheStageHolderV1 } = await source(join(library, "🧹️cache-gc/🪣️stage-sweep/🟦️.ts"));
const { snapshotPruneStagesV1 } = await source(join(library, "📸️snapshot/🪨️lane-store/🟦️.ts"));
const folder = dirname(checkoutSnapshotBaseV1(workspace));
const candidates = await Promise.all((await cacheStageFoldersV1(folder)).map(async name => {
  const stage = join(folder, name);
  return { name, holder: await cacheStageHolderV1(stage), used: statSync(stage).mtime.toISOString() };
}));
const available = () => { const sample = statfsSync(folder); return sample.bavail * sample.bsize; };
const before = available();
console.log(JSON.stringify({ folder, candidates, before }));
if (process.argv.includes("--apply")) {
  if (candidates.some(candidate => candidate.holder)) throw Error("A current stage owner was found");
  const retired = await snapshotPruneStagesV1(folder, Date.now(), { idleMs: 86400000, recent: 1, signal: AbortSignal.timeout(90_000) });
  console.log(JSON.stringify({ retired, after: available() }));
}
