import { existsSync, readdirSync, readFileSync, statfsSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { setTimeout as sleep } from "node:timers/promises";

const [sealedOwner, promotionOwner, retentionOwner] = process.argv.slice(2);
const { sealedStoreDirectoryV1, sealedPointerOfV1, sealedEntryOfV1, readSealedPointerV1, sealedPolicyV1 } =
  await import(pathToFileURL(resolve(sealedOwner)).href);
const { withPromotionLockV1, collectSealedStoreV1 } = await import(pathToFileURL(resolve(promotionOwner)).href);
const root = process.cwd();
const store = sealedStoreDirectoryV1(root);
const available = () => {
  const sample = statfsSync(store);
  return sample.bavail * sample.bsize;
};
const before = available();
if (retentionOwner) {
  const { withPartitionRootsV1 } = await import(pathToFileURL(resolve(retentionOwner)).href);
  const rows = withPartitionRootsV1(root, sealedPolicyV1, roots => roots);
  const byEntry = Object.fromEntries([...new Set(rows.map(row => row.entry))]
    .map(entry => [entry, new Set(rows.filter(row => row.entry === entry).map(row => row.digest)).size]));
  console.log(JSON.stringify({ protectedRoots: rows.length, byEntry,
    absent: Object.keys(byEntry).filter(entry => !existsSync(join(root, entry))) }));
  process.exit(0);
}
const stop = new AbortController();
process.once("SIGINT", () => stop.abort());
process.once("SIGTERM", () => stop.abort());
const results = [];
for (const item of readdirSync(store, { withFileTypes: true })) {
  stop.signal.throwIfAborted();
  if (!item.isDirectory()) continue;
  const directory = join(store, item.name);
  let pointer;
  try { pointer = sealedPointerOfV1(JSON.parse(readFileSync(join(directory, "current.json"), "utf8"))); }
  catch { continue; }
  if (!pointer) continue;
  const entry = sealedEntryOfV1(root, pointer.entry);
  if (entry.directory !== directory) continue;
  const result = await withPromotionLockV1(entry, {
    policy: sealedPolicyV1, signal: stop.signal, now: Date.now,
    sleep: (milliseconds, signal) => sleep(milliseconds, undefined, { signal }),
    step: () => {}, served: () => false, waiting: () => {}, demanding: false,
  }, async () => {
    const current = readSealedPointerV1(entry);
    if (current) return collectSealedStoreV1(root, entry, current, Date.now());
  });
  if (result?.removed) results.push({ entry: pointer.entry, ...result });
}
console.log(JSON.stringify({ before, after: available(), results }));
