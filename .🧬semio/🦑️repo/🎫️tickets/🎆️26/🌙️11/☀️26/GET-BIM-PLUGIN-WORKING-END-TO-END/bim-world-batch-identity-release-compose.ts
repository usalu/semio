import assert from "node:assert/strict";
import { link, lstat, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { repairedSuccessorSourceLayersV1 } from "./bim-repaired-release-layers.ts";

const folder = import.meta.dirname;
const generated = join(folder, "🗑️generated");
const schema = "semio.bim.source-layer-review/v1";
const parentPin = "560c8921a78a7dffadd3ee7a69bc138a0ba8f439d7c3bec6e2e5847b30d9c70b";
const frozenPin = "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01";
const world = "\u{1f9f0}\uFE0Fframework/\u{1f6cd}\uFE0Fproducts/\u{1f4bb}\uFE0Fos/\u{1f528}\uFE0Fmodules/\u{1f4fa}\uFE0Frenderer/\u{1f9d1}\u200D\u{1f3a8}engine/\u{1f9f1}\uFE0Felements/\u{1f310}\uFE0FWorld3dHost/";
const sourcePath = world + "\u{1f9f1}\uFE0Finstance-layers/\u{1f9e9}\uFE0Finstance-batch-layer/\u{1f7e6}\uFE0F.tsx";
const testPath = world + "\u{1f9ea}\uFE0Ftests/\u{1f9e9}\uFE0Fbatch-identity/\u{1f7e6}\uFE0F.test.ts";
const fixturePaths = ["world-batch-identity.json", "world-batch-identity.schema.json"].map(name => world + "\u{1f9eb}\uFE0Ffixtures/" + name);
const folderStageName = "bim-folder-aborted-revalidation-stage";
const folderPath = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📁️folder/🟦️.ts";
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

/** 🎯️ Adds the verified instance-batch identity and halo stage to the combined release review. */
export async function composeBimWorldBatchIdentityReleaseV1(stageName: string, stagePin: string, folderPin: string) {
  assert.match(stageName, /^bim-world-batch-identity-stage(?:-v[0-9]+)?$/);
  const stageDirectory = join(generated, stageName);
  const layers = repairedSuccessorSourceLayersV1(folder, parentPin);
  const readReview = async (location: string, pin: string) => JSON.parse((await pinned(location, pin)).toString("utf8")) as Review;
  const [parent, stage, folderReview, frozen, intermediate] = await Promise.all([
    readReview(join(generated, "bim-world-suppression-fit-" + parentPin.slice(0, 20) + ".json"), parentPin),
    readReview(join(stageDirectory, "review.json"), stagePin),
    readReview(join(generated, folderStageName, "review.json"), folderPin),
    pinned(layers[0]!.output, frozenPin).then(raw => JSON.parse(raw.toString("utf8")) as { root: string }),
    Promise.all([...layers.slice(1, 5), layers[6]!].map(layer => readReview(layer.review, layer.reviewPin))),
  ]);
  assert.equal(parent.schema, schema);
  assert.equal(parent.changes.length, 195);
  assert.equal(stage.schema, schema);
  assert.equal(stage.baseReviewSha256, parentPin);
  assert.equal(stage.changes.length, 4);
  const paths = new Set(stage.changes.map(row => row.path));
  assert.equal(paths.size, stage.changes.length);
  assert.deepEqual([...paths].sort(), [sourcePath, testPath, ...fixturePaths].sort());
  assert.equal(folderReview.schema, schema);
  assert.equal(folderReview.changes.length, 1);
  const folderRow = folderReview.changes[0]!;
  assert.equal(folderRow.path, folderPath);
  assert.equal(folderRow.source, "object");
  assert.ok(folderRow.before);
  assert.ok(![parent, ...intermediate].some(review => review.changes.some(row => paths.has(row.path) || row.path === folderPath)));
  const objects = await Promise.all(stage.changes.map(async row => {
    assert.ok(row.stage === "host" && row.source === "object", row.path);
    assert.ok(Buffer.byteLength(resolve(row.path)) <= 256, row.path);
    const preimage = join(frozen.root, row.path);
    if (row.before === null) await assert.rejects(lstat(preimage), { code: "ENOENT" });
    else await pinned(preimage, row.before);
    return { row, bytes: await pinned(join(stageDirectory, row.after), row.after) };
  }));
  assert.ok(Buffer.byteLength(resolve(folderPath)) <= 256, folderPath);
  const [folderBytes] = await Promise.all([
    pinned(join(generated, folderStageName, folderRow.after), folderRow.after),
    pinned(join(frozen.root, folderPath), folderRow.before),
  ]);
  objects.push({ row: { ...folderRow, stage: "host" }, bytes: folderBytes });
  const changes = [...parent.changes, ...objects.map(object => object.row)];
  assert.equal(changes.length, 200);
  assert.equal(new Set(changes.map(row => row.path)).size, changes.length);
  const serialized = Buffer.from(JSON.stringify({ schema, changes }) + "\n");
  const pin = digest(serialized);
  const output = "bim-world-batch-identity-" + pin.slice(0, 20) + ".json";
  await Promise.all(objects.map(({ row, bytes }) => publish(join(generated, "sheet-objects", row.after), bytes)));
  await publish(join(generated, output), serialized);
  return { pin, output, paths: changes.length, stagePin, folderPin };
}

if (import.meta.main) {
  const [stageName, stagePin, folderPin, extra] = Bun.argv.slice(2);
  assert.ok(stageName && stagePin && folderPin && !extra, "Specify the exact batch and folder source stages");
  console.log(JSON.stringify(await composeBimWorldBatchIdentityReleaseV1(stageName, stagePin, folderPin)));
}
