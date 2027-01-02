import assert from "node:assert/strict";
import { link, lstat, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { repairedSuccessorSourceLayersV1 } from "./bim-repaired-release-layers.ts";

const folder = import.meta.dirname;
const generated = join(folder, "🗑️generated");
const schema = "semio.bim.source-layer-review/v1";
const parentPin = "f4f736f961207ab7098225922f62af861c6ae1653123ed36b0f4e6d8311175c8";
const frozenPin = "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01";
const canvas = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/";
const sourcePath = canvas + "🎯️keyboard-cursor/🟦️.tsx";
const testPrefix = canvas + "🧪️tests/🎯️keyboard-cursor/";
const fixturePrefix = canvas + "🧪️tests/🧫️fixtures/🎯️keyboard-cursor/";
const digest = (data: Uint8Array | string) => Bun.SHA256.hash(data, "hex");

type Row = Readonly<{ stage: string; path: string; before: string | null; after: string; source: string }>;
type Review = Readonly<{ schema: string; changes: readonly Row[]; baseReviewSha256?: string }>;

async function pinned(location: string, pin: string) {
  assert.match(pin, /^[a-f0-9]{64}$/);
  assert.ok((await lstat(location)).isFile(), location);
  const bytes = await readFile(location);
  assert.equal(digest(bytes), pin, location);
  return bytes;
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

/** ⌨️ Verifies the keyboard cursor stage against the approved native ancestry before combining it with the release review. */
export async function composeBimKeyboardSpeechReleaseV1(stageName: string, stagePin: string) {
  assert.match(stageName, /^bim-keyboard-speech-stage(?:-v[0-9]+)?$/);
  const stageDirectory = join(generated, stageName);
  const layers = repairedSuccessorSourceLayersV1(folder, parentPin);
  const readReview = async (location: string, pin: string) => JSON.parse((await pinned(location, pin)).toString("utf8")) as Review;
  const [parent, stage, frozen, intermediate] = await Promise.all([
    readReview(join(generated, "bim-world-gesture-" + parentPin.slice(0, 20) + ".json"), parentPin),
    readReview(join(stageDirectory, "review.json"), stagePin),
    pinned(layers[0]!.output, frozenPin).then(raw => JSON.parse(raw.toString("utf8")) as { root: string }),
    Promise.all([...layers.slice(1, 5), layers[6]!].map(layer => readReview(layer.review, layer.reviewPin))),
  ]);
  assert.equal(parent.schema, schema);
  assert.equal(parent.changes.length, 185);
  assert.equal(stage.schema, schema);
  assert.equal(stage.baseReviewSha256, parentPin);
  assert.equal(stage.changes.length, 4);
  const paths = new Set(stage.changes.map(row => row.path));
  assert.equal(paths.size, stage.changes.length);
  assert.ok(paths.has(sourcePath));
  const tests = [...paths].filter(path => path.startsWith(testPrefix) && /^🟦️\.tsx?$/u.test(path.slice(testPrefix.length)));
  const fixtures = [...paths].filter(path => path.startsWith(fixturePrefix) && /^[a-z0-9-]+(?:\.schema)?\.json$/u.test(path.slice(fixturePrefix.length)));
  assert.equal(tests.length, 1);
  assert.equal(fixtures.length, 2);
  assert.deepEqual(fixtures.sort(), [fixturePrefix + "cursor-speech.json", fixturePrefix + "cursor-speech.schema.json"]);
  assert.ok(![parent, ...intermediate].some(review => review.changes.some(row => paths.has(row.path))));
  const objects = await Promise.all(stage.changes.map(async row => {
    assert.ok(row.stage === "host" && row.source === "object", row.path);
    assert.ok(Buffer.byteLength(resolve(row.path)) <= 256, row.path);
    const preimage = join(frozen.root, row.path);
    if (row.before === null) await assert.rejects(lstat(preimage), { code: "ENOENT" });
    else await pinned(preimage, row.before);
    return { row, bytes: await pinned(join(stageDirectory, row.after), row.after) };
  }));
  const changes = [...parent.changes, ...objects.map(object => object.row)];
  assert.equal(changes.length, 189);
  assert.equal(new Set(changes.map(row => row.path)).size, changes.length);
  const serialized = Buffer.from(JSON.stringify({ schema, changes }) + "\n");
  const pin = digest(serialized);
  const output = "bim-keyboard-speech-" + pin.slice(0, 20) + ".json";
  await Promise.all(objects.map(({ row, bytes }) => publish(join(generated, "sheet-objects", row.after), bytes)));
  await publish(join(generated, output), serialized);
  return { pin, output, paths: changes.length, stagePin };
}

if (import.meta.main) {
  const [stageName, stagePin, extra] = Bun.argv.slice(2);
  assert.ok(stageName && stagePin && !extra, "Specify the keyboard cursor stage and its exact pin");
  console.log(JSON.stringify(await composeBimKeyboardSpeechReleaseV1(stageName, stagePin)));
}
