import assert from "node:assert/strict";
import { link, lstat, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { applyPatch, parsePatch } from "diff";

const folder = import.meta.dirname;
const root = join(folder, "🗑️generated");
const sha = (bytes: Uint8Array | string) => Bun.SHA256.hash(bytes, "hex");
const parentPin = "06776a145f4f1e88c29806ead102f4a5f954554510b58010bd0958666a600d2a";
const previewPin = "05de44f1cfbe59f43c276d63a2b255440242567bc73f2980b1b4b14d188615e5";
const toolingPin = "10f5275846425c085f3ee5bef638380b7cbfa02c17a6bf95c9f36244bb6b310b";
const schema = "semio.bim.source-layer-review/v1";
const targets = new Map([
  ["ef7d3e71853f4ce942f81d1f72665296eda27ccb70791c03f464b418ae9d82a0", "555c64298b97b9cdf5340ca2a8f9b4b1f81bf34039e0bb2f32cfa03964d87330"],
  ["c4f2a29aeaaf83feb8bd23dff66ea494ad4026fc1e6a8fb9c9c710333dad8d52", "aa174ba0bdf0c603ef76f9ffe0108a62eff5d1ceae291cec13dda59f77500c31"],
]);
type Row = Readonly<{ stage: string; path: string; before: string | null; after: string; source: string }>;
type Review = Readonly<{ schema: string; changes: readonly Row[] }>;

async function pinned(path: string, pin: string) {
  assert.ok((await lstat(path)).isFile(), "Expected an exact physical release input " + path);
  const bytes = await readFile(path);
  assert.equal(sha(bytes), pin, path);
  return bytes.toString("utf8");
}

async function publish(path: string, contents: string) {
  const temp = await mkdtemp(join(dirname(path), "view-"));
  try {
    const file = join(temp, "x");
    await writeFile(file, contents, { flag: "wx" });
    try { await link(file, path); }
    catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
      await pinned(path, sha(contents));
    }
  } finally { await rm(temp, { recursive: true, force: true }); }
}

/** 📰 Composes the bounded IFC view labels over the selected combined release. */
export async function prepareBimIfcModelViewsReleaseV1() {
  const [parent, preview, tooling] = await Promise.all([
    pinned(join(root, "bim-spawned-release-06776a145f4f1e88c298.json"), parentPin),
    pinned(join(folder, "bim-ifc-header-preview-shared-layer-review.json"), previewPin),
    pinned(join(folder, "bim-tooling-projection-layer-review.json"), toolingPin),
  ]).then(rows => rows.map(row => JSON.parse(row) as Review));
  assert.ok(parent && preview && tooling && [parent, preview, tooling].every(review => review.schema === schema));
  assert.equal(parent.changes.length, 145);
  assert.equal(new Set(parent.changes.map(row => row.path)).size, 145);
  await Promise.all(parent.changes.map(row => pinned(join(root, "sheet-objects", row.after), row.after)));
  const patch = parsePatch(await pinned(join(folder, "bim-ifc-model-views.patch"), "5c4efa1da36595cbbd0e9dad88b6f9b77f7ae96c9184a419cb204467ec16b80a"));
  assert.equal(patch.length, targets.size);
  const outputs = await Promise.all([...targets].map(async ([before, after]) => {
    const rows = preview.changes.filter(row => row.after === before);
    assert.equal(rows.length, 1);
    const base = rows[0]!;
    assert.ok(base.source === "object" && base.path.includes("/📰️header-preview/"));
    assert.ok(![...parent.changes, ...tooling.changes].some(row => row.path === base.path), "IFC preview overlaps a later release layer");
    const section = patch.find(row => row.newFileName === base.path && row.oldFileName === base.path);
    assert.ok(section, "Expected a patch for the exact IFC preview path");
    const old = await pinned(join(root, "sheet-objects", before), before);
    const object = applyPatch(old, section, { fuzzFactor: 0 });
    assert.ok(typeof object === "string" && sha(object) === after, "IFC preview patch bytes differ");
    return { row: { ...base, before, after }, object };
  }));
  return { review: { schema, changes: [...parent.changes, ...outputs.map(({ row }) => row)] }, outputs };
}

if (import.meta.main) {
  const { review, outputs } = await prepareBimIfcModelViewsReleaseV1();
  await Promise.all(outputs.map(({ row, object }) => publish(join(root, "sheet-objects", row.after), object)));
  const contents = JSON.stringify(review) + "\n";
  const pin = sha(contents);
  const name = "bim-ifc-model-views-" + pin.slice(0, 20) + ".json";
  await publish(join(root, name), contents);
  console.log(JSON.stringify({ name, pin, parentPin, paths: review.changes.length }));
}
