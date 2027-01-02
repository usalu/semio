import { createHash } from "node:crypto";
import { createReadStream, createWriteStream } from "node:fs";
import { rename, stat, statfs, unlink } from "node:fs/promises";
import { join } from "node:path";
import { pipeline } from "node:stream/promises";
import { createGunzip, createGzip } from "node:zlib";

const directory = join(import.meta.dir, "🗑️generated");
const logs = [
  "462-remodel-release-media-action.log",
  "450-remodel-release-camera-action.log",
  "441-remodel-native-resolved-workspace.log",
  "421-remodel-native-after-test-declaration-restore.log",
  "403-remodel-native-after-disk-admission.log",
  "353-remodel-native-current-closure.log",
  "339-remodel-native-locked-tests-check-after-wiring.log",
  "312-remodel-native-locked-tests-check.log",
  "295-remodel-native-after-pending-view.log",
  "293-remodel-native-after-archive-initializer.log",
  "291-remodel-native-room-retry.log",
  "270-remodel-native-after-history-head.log",
];

async function digest(source) {
  const hash = createHash("sha256");
  for await (const chunk of source) hash.update(chunk);
  return hash.digest("hex");
}

const room = async () => {
  const value = await statfs("/Volumes/SemioBuild/state");
  return value.bavail * value.bsize;
};

const before = await room();
let saved = 0;
for (const name of logs) {
  const path = join(directory, name);
  const input = Bun.file(path);
  if (!await input.exists()) continue;
  const old = await stat(path);
  const tail = await input.slice(Math.max(0, old.size - 1800)).text();
  if (!/ended with exit code (?:101|1|130)|Bun v\d+\.\d+\.\d+ \(/u.test(tail)) continue;
  const temporary = path + ".tmp.gz";
  try {
    await pipeline(createReadStream(path), createGzip(), createWriteStream(temporary, { flags: "wx" }));
    const archive = createReadStream(temporary).pipe(createGunzip());
    const [originalHash, archivedHash, current, zipped] = await Promise.all([
      digest(createReadStream(path)), digest(archive), stat(path), stat(temporary),
    ]);
    if (originalHash !== archivedHash || current.ino !== old.ino || current.size !== old.size || current.mtimeMs !== old.mtimeMs) {
      throw Error("Input changed while archiving " + name);
    }
    await rename(temporary, path + ".gz");
    await unlink(path);
    saved += old.size - zipped.size;
  } catch (error) {
    await unlink(temporary).catch(() => {});
    throw error;
  }
}
console.log(JSON.stringify({ saved, freeBefore: before, freeAfter: await room() }));
