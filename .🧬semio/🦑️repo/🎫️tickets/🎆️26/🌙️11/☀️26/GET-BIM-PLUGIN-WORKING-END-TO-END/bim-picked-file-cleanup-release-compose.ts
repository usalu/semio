import assert from "node:assert/strict";
import { link, lstat, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { applyPatch, parsePatch } from "diff";
import { prepareBimOutlinePresentationReleaseV1 } from "./bim-outline-presentation-release-compose.ts";

const folder = import.meta.dirname;
const root = join(folder, "🗑️generated");
const digest = (bytes: Uint8Array | string) => Bun.SHA256.hash(bytes, "hex");
const parentPin = "dc628bfecb2efcae2f23c7b9cdc159187096c179f3390d9781782c924abcfa4b";
const before = "3b09f3f156955fbc0ce7e063e51eb908b1058de8a771d737b51128d2e1a7d157";
const after = "b956fa262fcefc058d149ef9196f2287d24a00d1e1e43a49834d474204218ea2";
type Row = Readonly<{ stage: string; path: string; before: string | null; after: string; source: string }>;

async function pinned(path: string, pin: string) {
  assert.ok((await lstat(path)).isFile(), "Expected an exact physical release input " + path);
  const bytes = await readFile(path);
  assert.equal(digest(bytes), pin, path);
  return bytes.toString("utf8");
}

async function publish(path: string, value: string) {
  const temp = await mkdtemp(join(dirname(path), "open-"));
  try {
    const file = join(temp, "x");
    await writeFile(file, value, { flag: "wx" });
    try { await link(file, path); }
    catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
      await pinned(path, digest(value));
    }
  } finally { await rm(temp, { recursive: true, force: true }); }
}

/** 📂 Adds recoverable file-open cleanup to the selected combined BIM release. */
export async function prepareBimPickedFileCleanupReleaseV1() {
  const [parent, preview, tooling, original, patch] = await Promise.all([
    prepareBimOutlinePresentationReleaseV1(),
    pinned(join(folder, "bim-ifc-header-preview-shared-layer-review.json"), "05de44f1cfbe59f43c276d63a2b255440242567bc73f2980b1b4b14d188615e5").then(s => JSON.parse(s) as {changes:Row[]}),
    pinned(join(folder, "bim-tooling-projection-layer-review.json"), "10f5275846425c085f3ee5bef638380b7cbfa02c17a6bf95c9f36244bb6b310b").then(s => JSON.parse(s) as {changes:Row[]}),
    pinned(join(root, "sheet-objects", before), before),
    pinned(join(folder, "bim-picked-file-cleanup.patch"), "9e54d3ce746f68c2506483ce2697fdca10a3d497da163c5eb7ace46526438fc1").then(parsePatch),
  ]);
  assert.equal(digest(JSON.stringify(parent.review) + "\n"), parentPin);
  assert.equal(parent.review.changes.length, 153);
  const matches = preview.changes.filter(row => row.after === before);
  assert.equal(matches.length, 1);
  const row = matches[0]!;
  assert.ok(row.path.includes("/📂️picked-file-opening/") && row.source === "object");
  assert.ok(![...parent.review.changes, ...tooling.changes].some(change => change.path === row.path), "File-open cleanup overlaps a later release layer");
  assert.equal(patch.length, 1);
  assert.equal(patch[0]!.oldFileName, row.path);
  assert.equal(patch[0]!.newFileName, row.path);
  const contents = applyPatch(original, patch[0]!, { fuzzFactor: 0 });
  assert.ok(typeof contents === "string" && digest(contents) === after, "File-open cleanup patch does not apply");
  return { review: { schema: parent.review.schema, changes: [...parent.review.changes, { ...row, before, after }] }, contents, pin: after };
}

if (import.meta.main) {
  const result = await prepareBimPickedFileCleanupReleaseV1();
  await publish(join(root, "sheet-objects", result.pin), result.contents);
  const contents = JSON.stringify(result.review) + "\n";
  const pin = digest(contents);
  const name = "bim-picked-file-cleanup-" + pin.slice(0, 20) + ".json";
  await publish(join(root, name), contents);
  console.log(JSON.stringify({ name, pin, parentPin, paths: result.review.changes.length }));
}
