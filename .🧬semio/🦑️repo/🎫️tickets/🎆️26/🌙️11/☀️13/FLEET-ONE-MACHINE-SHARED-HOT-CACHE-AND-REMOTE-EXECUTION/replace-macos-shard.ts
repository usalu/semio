import { execFile } from "node:child_process";
import { existsSync, linkSync, lstatSync, mkdirSync, mkdtempSync, readdirSync, renameSync, rmSync, rmdirSync, statfsSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { promisify } from "node:util";

const root = resolve(import.meta.dir, "../../../../../../..");
const framework = join(root, "🧰️framework");
const volume = join(framework, "🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts");
const units = join(framework, "🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache");
const { createNativeImageShardDarwinLifecycleV1, nativeImageShardFoldV1, nativeImageShardHomeLayoutV1, nativeImageShardLayoutV1, nativeImageShardMountedV1, readNativeImageShardLedgerV1 } = await import(volume);
const { laneLiveV1, lanePathsV1 } = await import(join(units, "🧵️lane/🟦️.ts"));
const { tryClaimV1 } = await import(join(units, "🔒️lock/🟦️.ts"));
const { UNIT_CACHE_POLICY_V1 } = await import(join(units, "🔏️key/🟦️.ts"));
const { laneImageLockV1 } = await import(join(units, "🧵️lane/🏊️pool/🧩️image/🟦️.ts"));

const id = "pa8a840";
const partition = join(root, ".cache/b/r");
const home = nativeImageShardHomeLayoutV1(partition);
const unitRoot = join(home.mountPoint, "u");
const output = join(import.meta.dir, "🗑️generated");
const halt = new AbortController();
process.on("SIGINT", () => halt.abort());
process.on("SIGTERM", () => halt.abort());
const runFile = promisify(execFile);
const run = async (program: string, args: readonly string[], timeout = 45_000) =>
  (await runFile(program, [...args], { timeout, maxBuffer: 1024 * 1024 })).stdout;
const detach = (mount: string) => run("/usr/bin/hdiutil", ["detach", mount]);
const attach = (mount: string, image: string) =>
  run("/usr/sbin/diskutil", ["image", "attach", "--nobrowse", "--mountOptions", "owners", "--mountPoint", mount, image]);
const markers = [".fseventsd/no_log", ".metadata_never_index"];
const quiet = (mount: string) => markers.every(name => {
  try { return lstatSync(join(mount, name)).isFile(); }
  catch { return false; }
});

if (process.platform !== "darwin" || !nativeImageShardMountedV1(home.mountPoint)) throw Error("The macOS Cargo home image must be mounted");
const claim = tryClaimV1(join(unitRoot, UNIT_CACHE_POLICY_V1.layout.locks), "lane-" + id, "replace the drained cache image");
if (!claim) throw Error("The cache lane is claimed");
try {
  await laneImageLockV1(unitRoot, halt.signal)(async () => {
    const record = nativeImageShardFoldV1(readNativeImageShardLedgerV1(partition)).get(id);
    if (!record || record.path !== "u/l/" + id) throw Error("The cache shard ledger entry changed");
    const live = nativeImageShardLayoutV1(partition, record);
    if (!nativeImageShardMountedV1(live.mountPoint) || laneLiveV1(lanePathsV1(unitRoot, id), Date.now())) throw Error("The mounted cache lane has not drained");
    if (quiet(live.mountPoint)) {
      console.log("The cache shard already has both silence markers");
      return;
    }
    const space = statfsSync(dirname(live.image));
    if (space.bavail * space.bsize < 8 * 1024 ** 3) throw Error("Insufficient host space to stage the replacement");
    mkdirSync(output, { recursive: true });
    const staging = mkdtempSync(join(output, "swap-"));
    const stagingMount = join(staging, "m");
    const previous = join(staging, "previous.dmg");
    const staged = nativeImageShardLayoutV1(staging, record);
    let recover = false;
    try {
      if (lstatSync(staging).dev !== lstatSync(live.image).dev) throw Error("The image swap requires one backing filesystem");
      const lifecycle = createNativeImageShardDarwinLifecycleV1({ run });
      await lifecycle.create(staged, record.capacityBytes);
      halt.signal.throwIfAborted();
      mkdirSync(stagingMount);
      await attach(stagingMount, staged.image);
      if (!quiet(stagingMount)) throw Error("Staged cache image lacks its first-mount silence markers");
      const entries = readdirSync(live.mountPoint).filter(name => ![".fseventsd", ".metadata_never_index", ".Spotlight-V100", ".Trashes", ".TemporaryItems"].includes(name));
      for (const name of entries) {
        halt.signal.throwIfAborted();
        await run("/usr/bin/ditto", [join(live.mountPoint, name), join(stagingMount, name)]);
      }
      if (!entries.every(name => existsSync(join(stagingMount, name)))) throw Error("Staged cache payload is incomplete");
      await detach(stagingMount);
      halt.signal.throwIfAborted();
      console.log("Replacement verified in staging. Switching the drained volume.");
      await detach(live.mountPoint);
      try {
        linkSync(live.image, previous);
        recover = true;
        renameSync(staged.image, live.image);
        await attach(live.mountPoint, live.image);
        if (!quiet(live.mountPoint) || !entries.every(name => existsSync(join(live.mountPoint, name)))) throw Error("Replacement mount did not verify");
        recover = false;
      } catch (error) {
        if (nativeImageShardMountedV1(live.mountPoint)) await detach(live.mountPoint);
        if (recover) renameSync(previous, live.image);
        await attach(live.mountPoint, live.image);
        recover = false;
        throw error;
      }
      console.log(JSON.stringify({ id, entries, markers, capacityBytes: record.capacityBytes }));
    } finally {
      if (nativeImageShardMountedV1(stagingMount)) await detach(stagingMount);
      if (!recover) rmSync(staging, { recursive: true, force: true });
      try { rmdirSync(output); } catch {}
    }
  });
} finally {
  claim.release();
}
