import assert from "node:assert/strict";
import { link, lstat, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, isAbsolute, join } from "node:path";
import { applyPatch, parsePatch } from "diff";
import { prepareBimScheduleSuccessorV1 } from "./bim-schedule-successor-compose.ts";

const folder = import.meta.dirname;
const root = join(folder, "🗑️generated");
const stage = join(root, "bim-spawned-refresh-owner-stage-1625-v2");
const parentPin = "034c02bfc5e7f458d05ca3e0e7a8c598c603bd320d0de32dcb945b1a0cd3a087";
const descriptorPin = "d1d25ddc21d41055b3d9b23e624b446ca007f1030778a47294abf08a4ac8247c";
const snapshotPin = "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01";
const path = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛫️spawned-session/🔶️document-services/🟦️.ts";
const before = "dfd76a8102091e1745ab912a46287fa3ba6e86f958aa7ca5e5074737cb941baa";
const after = "3e89953ef877a791b3d9d797f8e185ae1eee4263480f2a24c5bd97117b9d222b";
const sha = (bytes: Uint8Array | string) => Bun.SHA256.hash(bytes, "hex");

const intervening = [
  [root, "bim-dxf-cargo-layer-review-1739-repaired-8d49f639285a13c13416.json", "8d49f639285a13c134167636b8a4c18140d7eb930e1c34d44ad966adeb070c73"],
  [root, "bim-dxf-mounted-cancel-merged.json", "5085a8a753f3f753ebcfa507e07786674d0b0abf695e197bf63c4b97ba40bee0"],
  [folder, "bim-dxf-history-limit-layer-review.json", "4d39a87f5812d2426efb37bd50e79c9152bf854fd1d4bbeb7e5790661dc8e8f3"],
  [folder, "bim-ifc-header-preview-shared-layer-review.json", "05de44f1cfbe59f43c276d63a2b255440242567bc73f2980b1b4b14d188615e5"],
  [folder, "bim-tooling-projection-layer-review.json", "10f5275846425c085f3ee5bef638380b7cbfa02c17a6bf95c9f36244bb6b310b"],
] as const;

async function pinned(file: string, pin: string) {
  assert.ok((await lstat(file)).isFile(), "Expected an exact physical release input " + file);
  const bytes = await readFile(file);
  assert.equal(sha(bytes), pin, file);
  return bytes.toString("utf8");
}

async function publish(file: string, contents: string) {
  const temp = await mkdtemp(join(dirname(file), "sr-"));
  try {
    const input = join(temp, "x");
    await writeFile(input, contents, { flag: "wx" });
    try { await link(input, file); }
    catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
      await pinned(file, sha(contents));
    }
  } finally { await rm(temp, { recursive: true, force: true }); }
}

/** 🪟 Adds the tested spawned-window guard to the exact combined release source review. */
export async function prepareBimSpawnedReleaseV1() {
  const [parentBytes, descriptorBytes, snapshotBytes, ancestors] = await Promise.all([
    pinned(join(root, "bim-schedule-successor-034c02bfc5e7f458d05c.json"), parentPin),
    pinned(join(stage, "patch-stage.json"), descriptorPin),
    pinned(join(root, "bim-candidate-source-1625.json"), snapshotPin),
    Promise.all(intervening.map(async ([directory, name, pin]) => JSON.parse(await pinned(join(directory, name), pin)))),
  ]);
  const descriptor = JSON.parse(descriptorBytes);
  assert.equal(descriptor.schema, "semio.bim.source-patch-stage/v1");
  assert.equal(descriptor.baseReviewSha256, parentPin);
  assert.deepEqual(descriptor.files, [{ path, pre: before, post: after }]);
  const parent: Awaited<ReturnType<typeof prepareBimScheduleSuccessorV1>>["review"] = JSON.parse(parentBytes);
  assert.equal(parent.schema, "semio.bim.source-layer-review/v1");
  assert.equal(parent.changes.length, 144);
  assert.equal(new Set(parent.changes.map(row => row.path)).size, 144);
  assert.ok([...ancestors, parent].every(review => review.changes.every((row: { path: string }) => row.path !== path)),
    "Spawned guard overlaps the release ancestry");
  await Promise.all(parent.changes.map(row => pinned(join(root, "sheet-objects", row.after), row.after)));
  const snapshot = JSON.parse(snapshotBytes);
  assert.ok(typeof snapshot.root === "string" && isAbsolute(snapshot.root), "Expected frozen source root");
  const file = join(snapshot.root, path);
  assert.ok(Buffer.byteLength(file) <= 256, "Spawned source exceeds its path limit");
  const [original, patch] = await Promise.all([
    pinned(file, before), pinned(join(stage, "input.patch"), descriptor.patchSha256),
  ]);
  const sections = parsePatch(patch);
  assert.equal(sections.length, 1);
  const object = applyPatch(original, sections[0]!, { fuzzFactor: 0 });
  assert.ok(typeof object === "string", "The frozen spawned guard no longer applies");
  assert.equal(sha(object), after);
  const review = { schema: parent.schema, changes: [...parent.changes, { path, before, after, stage: "host", source: "object" }] };
  return { review, object, after, parentPin };
}

if (import.meta.main) {
  const result = await prepareBimSpawnedReleaseV1();
  await publish(join(root, "sheet-objects", result.after), result.object);
  const contents = JSON.stringify(result.review) + "\n";
  const pin = sha(contents);
  const name = "bim-spawned-release-" + pin.slice(0, 20) + ".json";
  await publish(join(root, name), contents);
  console.log(JSON.stringify({ name, pin, parentPin, paths: result.review.changes.length, selected: false }));
}
