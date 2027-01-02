import assert from "node:assert/strict";
import { link, lstat, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, isAbsolute, join } from "node:path";
import { applyPatch, parsePatch } from "diff";

const folder = import.meta.dirname;
const root = join(folder, "🗑️generated");
const digest = (bytes: Uint8Array | string) => Bun.SHA256.hash(bytes, "hex");
const schema = "semio.bim.source-layer-review/v1";
const parentPin = "6e4ff4711500a507e79f394879eabd025a9b01d4c1cfd312ee3d8774e07d101b";
const priorOutline = "370244bf2908c9670fb139635af9c6536d2c15e4733cf0b8e12a6310d0432b76";
const lifecycleOutline = "67008f80ae2f47c68befafc7b3514b12f6124792cc76ad7f61c80e690b282819";
const currentOutline = "506ca3bba9264acdaf537888967f1c0d587154b4c4d3d078fa0e63b34f22acac";
const frozenPin = "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01";
type Row = Readonly<{ stage: string; path: string; before: string | null; after: string; source: string }>;
type Review = Readonly<{ schema: string; changes: readonly Row[] }>;

const otherLayers = [
  [root, "bim-dxf-cargo-layer-review-1739-repaired-8d49f639285a13c13416.json", "8d49f639285a13c134167636b8a4c18140d7eb930e1c34d44ad966adeb070c73"],
  [root, "bim-dxf-mounted-cancel-merged.json", "5085a8a753f3f753ebcfa507e07786674d0b0abf695e197bf63c4b97ba40bee0"],
  [folder, "bim-dxf-history-limit-layer-review.json", "4d39a87f5812d2426efb37bd50e79c9152bf854fd1d4bbeb7e5790661dc8e8f3"],
  [folder, "bim-ifc-header-preview-shared-layer-review.json", "05de44f1cfbe59f43c276d63a2b255440242567bc73f2980b1b4b14d188615e5"],
  [folder, "bim-tooling-projection-layer-review.json", "10f5275846425c085f3ee5bef638380b7cbfa02c17a6bf95c9f36244bb6b310b"],
] as const;

async function pinned(path: string, pin: string) {
  assert.ok((await lstat(path)).isFile(), "Expected an exact physical release input " + path);
  const bytes = await readFile(path);
  assert.equal(digest(bytes), pin, path);
  return bytes.toString("utf8");
}

async function publish(path: string, value: string) {
  const temp = await mkdtemp(join(dirname(path), "outl-"));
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

/** 🌳 Binds the browser-side Outline lifecycle and active pager to the exact combined release. */
export async function prepareBimOutlinePresentationReleaseV1() {
  const [parent, lifecycle, frozen, patch, intermediates] = await Promise.all([
    pinned(join(root, "bim-ifc-model-views-6e4ff4711500a507e79f.json"), parentPin).then(s => JSON.parse(s) as Review),
    pinned(join(root, "bim-outline-presentation-lifecycle-v2.json"), "6a14c4e52a1da40a6cb71b7e2cca42e977ceb35acb0b7c2f7b8e14705b83e356").then(s => JSON.parse(s) as Review),
    pinned(join(root, "bim-candidate-source-1625.json"), frozenPin).then(s => JSON.parse(s) as { root: string }),
    pinned(join(folder, "bim-outline-pending-presentation.patch"), "5962f5696d114b6d84c3c2a55fc4a6fcb3fe62d43ecc4494038ec536b0610990").then(parsePatch),
    Promise.all(otherLayers.map(async ([directory, name, pin]) => JSON.parse(await pinned(join(directory, name), pin)) as Review)),
  ]);
  assert.equal(parent.schema, schema);
  assert.equal(lifecycle.schema, schema);
  assert.equal(parent.changes.length, 147);
  assert.equal(lifecycle.changes.length, 7);
  assert.equal(patch.length, 1);
  assert.ok(isAbsolute(frozen.root));
  const parentRows = new Map(parent.changes.map(row => [row.path, row]));
  assert.equal(parentRows.size, parent.changes.length);
  assert.equal(new Set(lifecycle.changes.map(row => row.path)).size, lifecycle.changes.length);
  await Promise.all(parent.changes.map(row => pinned(join(root, "sheet-objects", row.after), row.after)));
  const rows = [...parent.changes];
  let newOutline: string | undefined;
  for (const row of lifecycle.changes) {
    assert.equal(row.source, "object");
    assert.ok(intermediates.every(layer => !layer.changes.some(change => change.path === row.path)), "Outline lifecycle overlaps an intermediate layer");
    const object = await pinned(join(root, "sheet-objects", row.after), row.after);
    const previous = parentRows.get(row.path);
    if (row.after === lifecycleOutline) {
      assert.ok(previous && row.before === priorOutline && previous.after === priorOutline);
      assert.equal(patch[0]!.oldFileName, row.path);
      assert.equal(patch[0]!.newFileName, row.path);
      const result = applyPatch(object, patch[0]!, { fuzzFactor: 0 });
      assert.ok(typeof result === "string" && digest(result) === currentOutline, "Outline pager patch does not apply");
      newOutline = result;
      rows[rows.indexOf(previous)] = { ...previous, after: currentOutline };
    } else {
      assert.ok(!previous && row.before !== null);
      const preimage = join(frozen.root, row.path);
      assert.ok(preimage.length <= 256, "Outline lifecycle path exceeds its limit");
      await pinned(preimage, row.before);
      rows.push(row);
    }
  }
  assert.ok(newOutline && rows.length === 153);
  return { review: { schema, changes: rows }, outline: newOutline, outlinePin: currentOutline, parentPin };
}

if (import.meta.main) {
  const result = await prepareBimOutlinePresentationReleaseV1();
  await publish(join(root, "sheet-objects", result.outlinePin), result.outline);
  const contents = JSON.stringify(result.review) + "\n";
  const pin = digest(contents);
  const name = "bim-outline-presentation-" + pin.slice(0, 20) + ".json";
  await publish(join(root, name), contents);
  console.log(JSON.stringify({ name, pin, parentPin, paths: result.review.changes.length }));
}
