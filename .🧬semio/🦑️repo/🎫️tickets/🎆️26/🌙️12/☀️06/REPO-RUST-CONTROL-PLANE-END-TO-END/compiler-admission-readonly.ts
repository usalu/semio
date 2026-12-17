import { lstatSync, readFileSync, readdirSync } from "node:fs";
import { join, resolve, relative } from "node:path";
import { pathToFileURL } from "node:url";

const [root, repo, processRoot] = process.argv.slice(2);
const load = (path: string) => import(pathToFileURL(resolve(root, path)).href);
const native = join(processRoot, "📦️artifacts/🏗️native-build/💾️storage");
const base = join(repo, "⚡️caching/💾️storage/🔒️enforcement/📦️budget");
const [budget, declarations, receipts, directory] = await Promise.all([
  load(join(base, "🟦️.ts")),
  load(join(base, "🔣️policy.json")),
  load(join(base, "📌️receipt/🟦️.ts")),
  load(join(native, "📁️directory/🟦️.ts")),
]);
const partition = budget.repositoryPartitionBaseDirectoryV1(root, "rust");
const layout = directory.nativeDirectoryLayoutV1(partition);
const result = (body: () => unknown) => {
  try { return { state: "ok", value: body() }; }
  catch (error) { return { state: "refused", message: String(error.message).split("\n")[0] }; }
};
const foldRead = (path: string) => {
  const names = new Set(readdirSync(path));
  for (const name of names) {
    if (!/^[a-z][a-z0-9._-]*$/.test(name)) continue;
    const variant = name.toUpperCase();
    const actual = lstatSync(join(path, name));
    if (names.has(variant)) {
      const altered = lstatSync(join(path, variant));
      return altered.dev !== actual.dev || altered.ino !== actual.ino ? "sensitive" : "unresolved";
    }
    try {
      const altered = lstatSync(join(path, variant));
      return altered.dev === actual.dev && altered.ino === actual.ino ? "insensitive" : "unresolved";
    } catch (error) {
      if (error.code === "ENOENT") return "sensitive";
      throw error;
    }
  }
  return "unresolved";
};
const anchor = result(() => directory.readNativeDirectoryAnchorFileV1(partition));
const receipt = result(() => {
  const row = JSON.parse(readFileSync(layout.receipt, "utf8"));
  const file = lstatSync(layout.anchor);
  return { platform: row.platform, filesystemBytes: row.filesystemBytes, maximumPhysicalBytes: row.maximumPhysicalBytes,
    pin: receipts.readPartitionReceiptBytesV1(partition), anchorIdentityMatches: row.dev === file.dev && row.ino === file.ino && row.size === file.size };
});
const state = result(() => directory.observeNativeDirectoryStateV1(partition));
const mode = result(() => directory.nativeDirectoryCaseModeV1(partition));
const physical = result(() => {
  const directoryFacts = [partition, layout.root, layout.volume].map(path => lstatSync(path));
  return { sameDevice: directoryFacts.every(row => row.dev === directoryFacts[0].dev),
    rootDevice: directoryFacts[1].dev, volumeDevice: directoryFacts[2].dev,
    existingRootLookup: foldRead(layout.root) };
});
console.log(JSON.stringify({ canonical: relative(root, partition), declared: declarations.default.partitions.rust,
  anchor, receipt, state, mode, physical }));

