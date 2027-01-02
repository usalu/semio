import assert from "node:assert/strict";
import { link, lstat, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join, relative, resolve } from "node:path";
import { repairedSuccessorSourceLayersV1 } from "./bim-repaired-release-layers.ts";

const folder = import.meta.dirname;
const generated = join(folder, "🗑️generated");
const schema = "semio.bim.source-layer-review/v1";
const parentPin = "587b2c917893f1c1629e768bf64905a58ca5e8fac6bfe629869e96b15792cfa9";
const watcherName = "bim-browser-watch-overlap-stage";
const watcherPin = "b1f546790a29922ba227d8cdef5777114f9548785e03104e992654428c312eac";
const watcherPath = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🛤️archive-lane/🟦️.ts";
const watcherTestsName = "bim-browser-watch-regression-stage";
const watcherTestsPin = "aabe1c4d7b82a8588c15e71bafda1e28fe1cb6eb5e5897ae25d49c8201e694f2";
const watcherTestsPrefix = dirname(watcherPath) + "/🧪️tests/overlap";
const frozenPin = "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01";
const digest = (data: Uint8Array) => Bun.SHA256.hash(data, "hex");

type Row = Readonly<{ stage: string; path: string; before: string | null; after: string; source: string }>;
type Review = Readonly<{ schema: string; changes: readonly Row[]; baseReviewSha256?: string }>;

async function pinned(location: string, pin: string) {
  assert.match(pin, /^[a-f0-9]{64}$/);
  assert.ok((await lstat(location)).isFile(), location);
  const bytes = await readFile(location);
  assert.equal(digest(bytes), pin, location);
  return bytes;
}

async function readReview(location: string, pin: string): Promise<Review> {
  const review = JSON.parse((await pinned(location, pin)).toString("utf8")) as Review;
  assert.equal(review.schema, schema, location);
  return review;
}

async function publish(location: string, bytes: Uint8Array) {
  const temp = await mkdtemp(join(dirname(location), "store-"));
  try {
    const file = join(temp, "x");
    await writeFile(file, bytes, { flag: "wx" });
    try { await link(file, location); }
    catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
      await pinned(location, digest(bytes));
    }
  } finally { await rm(temp, { recursive: true, force: true }); }
}

/** 🪟 Adds the reviewed cropped-underlay stages to the current BIM release source. */
export async function composeBimClippedCanvasReleaseV1(stageName: string, stagePin: string, expectedPaths: readonly string[]) {
  assert.match(stageName, /^bim-canvas-clipped-fit-stage(?:-v[0-9]+)?$/);
  assert.ok(expectedPaths.length > 0);
  const directory = join(generated, stageName);
  const layers = repairedSuccessorSourceLayersV1(folder, parentPin);
  const [parent, stage, watcher, watcherTests, frozen, intermediate] = await Promise.all([
    readReview(join(generated, "bim-world-batch-identity-" + parentPin.slice(0, 20) + ".json"), parentPin),
    readReview(join(directory, "review.json"), stagePin),
    readReview(join(generated, watcherName, "review.json"), watcherPin),
    readReview(join(generated, watcherTestsName, "review.json"), watcherTestsPin),
    pinned(layers[0]!.output, frozenPin).then(raw => JSON.parse(raw.toString("utf8")) as { root: string }),
    Promise.all([...layers.slice(1, 5), layers[6]!].map(layer => readReview(layer.review, layer.reviewPin))),
  ]);
  assert.equal(parent.changes.length, 200);
  assert.equal(stage.baseReviewSha256, parentPin);
  const paths = new Set(stage.changes.map(row => row.path));
  assert.equal(paths.size, stage.changes.length);
  assert.deepEqual([...paths].sort(), [...expectedPaths].sort());
  assert.equal(watcher.changes.length, 1);
  const watcherRow = watcher.changes[0]!;
  assert.equal(watcherRow.path, watcherPath);
  const watcherPaths = [".json", ".schema.json", ".test.ts"].map(suffix => watcherTestsPrefix + suffix);
  assert.deepEqual(watcherTests.changes.map(row => row.path).sort(), [...watcherPaths].sort());
  assert.ok(watcherTests.changes.every(row => row.before === null));
  const existing = new Set([parent, ...intermediate].flatMap(review => review.changes.map(row => row.path)));
  const incoming = [
    ...stage.changes.map(row => ({ row, source: directory })),
    { row: { ...watcherRow, stage: "host" }, source: join(generated, watcherName) },
    ...watcherTests.changes.map(row => ({ row: { ...row, stage: "host" }, source: join(generated, watcherTestsName) })),
  ];
  const objects = await Promise.all(incoming.map(async ({ row, source }) => {
    assert.ok(row.stage === "host" && row.source === "object", row.path);
    assert.ok(!existing.has(row.path), row.path);
    const absolute = resolve(row.path);
    assert.equal(relative(process.cwd(), absolute).split(/[\\/]/).join("/"), row.path);
    assert.ok((row.path.includes("/📐️Canvas2dHost/") || row.path === watcherPath || watcherPaths.includes(row.path)) && !row.path.startsWith("../") && Buffer.byteLength(absolute) <= 256, row.path);
    const preimage = join(frozen.root, row.path);
    if (row.before === null) await assert.rejects(lstat(preimage), { code: "ENOENT" });
    else await pinned(preimage, row.before);
    return { row, bytes: await pinned(join(source, row.after), row.after) };
  }));
  const changes = [...parent.changes, ...objects.map(object => object.row)];
  assert.equal(new Set(changes.map(row => row.path)).size, changes.length);
  const serialized = Buffer.from(JSON.stringify({ schema, changes }) + "\n");
  const pin = digest(serialized);
  const output = "bim-canvas-clipped-fit-" + pin.slice(0, 20) + ".json";
  await Promise.all(objects.map(({ row, bytes }) => publish(join(generated, "sheet-objects", row.after), bytes)));
  await publish(join(generated, output), serialized);
  return { pin, output, paths: changes.length, stagePin, watcherPin, watcherTestsPin };
}

if (import.meta.main) {
  const [stageName, stagePin, ...paths] = Bun.argv.slice(2);
  assert.ok(stageName && stagePin && paths.length, "Specify the exact cropped canvas source stage and reviewed paths");
  console.log(JSON.stringify(await composeBimClippedCanvasReleaseV1(stageName, stagePin, paths)));
}
