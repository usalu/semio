/** 🗜️ Preserves verified byte-for-byte copies of completed Remodel build logs while returning ticket scratch. */
import { closeSync, existsSync, fsyncSync, lstatSync, openSync, readFileSync, statfsSync, unlinkSync, writeFileSync } from "node:fs";
import { gzipSync, gunzipSync } from "node:zlib";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const generated = fileURLToPath(new URL("./🗑️generated", import.meta.url));
const names = [
  "118-remodel-integrated-native-check.log",
  "209-remodel-native.log",
  "239-media-remodel-metadata.log",
  "246-remodel-native-room-watch.log",
  "261-remodel-native-after-image-dependency.log",
  "263-remodel-native-after-render-contract.log",
  "52-repo-clean.log",
  "62-remodel-model.log",
  "42-remodel-native-check.log",
  "63-remodel-model.log",
  "66-remodel-model.log",
  "40-thumbnail-route-test.log",
  "70-capture-model-tests.log",
  "57-remodel-model-native.log",
  "65-remodel-model.log",
  "67-remodel-editor-surfaces.log",
  "archive-handoff-editor-final.log",
  "47-remodel-native-check.log",
  "43-remodel-native-check.log",
  "84-capture-model-retest.log",
  "55-store-scanner-check.log",
  "59-remodel-model.log",
  "76-capture-session-products.log",
  "40-thumbnail-route-check.log",
  "58-remodel-model.log",
  "39-component.log",
  "42-remodel-online-metadata.json",
  "52-editor-assembly-native.log",
  "83-session-and-editor-check.log",
  "46-staging-diff-check.log",
  "68-capture-model.log"
];
const freeBytes = () => {
  const stat = statfsSync(generated);
  return stat.bavail * stat.bsize;
};
const before = freeBytes();
let archived = 0;
let saved = 0;
for (const name of names) {
  const original = join(generated, name);
  const target = original + ".gz";
  if (!existsSync(original)) continue;
  const first = lstatSync(original);
  if (!first.isFile() || first.nlink !== 1 || Date.now() - first.mtimeMs < 30 * 60 * 1000) continue;
  const source = readFileSync(original);
  const packed = gzipSync(source);
  if (packed.byteLength >= source.byteLength) continue;
  if (!existsSync(target)) {
    const file = openSync(target, "wx", first.mode & 0o777);
    try {
      writeFileSync(file, packed);
      fsyncSync(file);
    } finally {
      closeSync(file);
    }
  }
  if (!gunzipSync(readFileSync(target)).equals(source)) throw Error(`Evidence did not round-trip: ${name}`);
  const last = lstatSync(original);
  if (first.ino !== last.ino || first.size !== last.size || first.mtimeMs !== last.mtimeMs || first.ctimeMs !== last.ctimeMs) continue;
  unlinkSync(original);
  saved += (first.blocks - lstatSync(target).blocks) * 512;
  archived++;
}
console.log(JSON.stringify({ archived, saved, before, after: freeBytes() }));
