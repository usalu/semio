/** 🧰️ Prepares a scoped Repo landing for already-received custody consumers using exact authenticated peer bytes. */
import {strict as assert} from "node:assert";
import {createHash} from "node:crypto";
import {existsSync, mkdirSync, readFileSync, rmSync, writeFileSync} from "node:fs";
import {basename, dirname, join, relative, resolve} from "node:path";

const [target, run, knownWriterRun, fixtureRun, secondFixtureRun] = process.argv.slice(2);
assert.ok(target && basename(target) === "cs" && basename(dirname(target)) === "🗑️generated");
const stage = resolve(target);
const worktree = process.cwd();
const root = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store";
const schema = `${root}/🧬️schema/🔣️.json`;
const writer = `${root}/🟦️.ts`;
const lane = `${root}/🛤️archive-lane/🟦️.ts`;
const added = ["🟦️.ts", "🧱️active/🟦️.ts", "🧹️recovery/🟦️.ts"].map(leaf => `${root}/🔒️custody/${leaf}`);
const fixtures = ["record-pages.json", "custody-retirement.json", "retained-browser-attachment.json"].map(leaf => `${root}/🧪️tests/${leaf}`);
const sha = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
function verifiedRead(id: string | undefined, peer = "g1-server") {
  assert.match(id ?? "", /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u);
  const output = readFileSync(resolve(worktree, ".cache/f/runs", id!, "output.log"), "utf8");
  const response = JSON.parse(output.split("\n").find(line => line.startsWith("{"))!);
  assert.equal(response.target, peer);
  assert.equal(response.verb, "read");
  assert.equal(response.ok, true);
  const files = new Map<string, Uint8Array>();
  for (const row of response.result.rows) {
    assert.ok(!row.error && !files.has(row.path));
    const bytes = Buffer.from(row.base64, "base64");
    assert.equal(bytes.length, row.bytes);
    assert.equal(sha(bytes), row.sha256);
    files.set(row.path, bytes);
  }
  return files;
}
const current = verifiedRead(run);
const earlier = verifiedRead(knownWriterRun);
const manifestPath = join(stage, "stage.json");
const manifest = JSON.parse(readFileSync(manifestPath, "utf8"));
assert.ok(Object.entries(manifest.bases).every(([path, hash]) => path === schema || (added.includes(path) || fixtures.includes(path)) && hash === null));
const schemaBytes = readFileSync(schema);
const schemaArrived = sha(schemaBytes) === sha(current.get(schema)!);
if (!schemaArrived) assert.equal(manifest.bases[schema], sha(schemaBytes), "The local schema changed after checkout");
assert.deepEqual(readFileSync(lane), Buffer.from(current.get(lane)!));
assert.ok([current, earlier].some(capture => sha(readFileSync(writer)) === sha(capture.get(writer)!)), "The current writer was absent from the validated peer captures");
const local = JSON.parse(schemaBytes.toString("utf8"));
const incoming = JSON.parse(Buffer.from(current.get(schema)!).toString("utf8"));
const {definitions: have, ...baseSchema} = local;
const {definitions: next, ...incomingSchema} = incoming;
assert.deepEqual(baseSchema, incomingSchema);
for (const name of Object.keys(have)) {
  if (name === "CustodyProtocol") {
    for (const [field, value] of Object.entries(have[name].const)) assert.deepEqual(next[name].const[field], value);
  } else assert.deepEqual(next[name], have[name]);
}
const identicalArrivals = schemaArrived ? [schema] : [];
const missingLeaves: string[] = [];
for (const path of added) {
  assert.deepEqual(Buffer.from(current.get(path)!), Buffer.from(earlier.get(path)!));
  if (existsSync(path)) {
    assert.deepEqual(readFileSync(path), Buffer.from(current.get(path)!), `A local owner changed ${path}`);
    identicalArrivals.push(path);
  } else missingLeaves.push(path);
}
const missingFixtures: string[] = [];
if (fixtureRun || secondFixtureRun) {
  const first = verifiedRead(fixtureRun);
  const second = verifiedRead(secondFixtureRun, "g1-m01");
  for (const path of fixtures) {
    const bytes = Buffer.from(first.get(path)!);
    assert.deepEqual(bytes, Buffer.from(second.get(path)!));
    JSON.parse(bytes.toString("utf8"));
    if (existsSync(path)) {
      assert.deepEqual(readFileSync(path), bytes);
      identicalArrivals.push(path);
      continue;
    }
    missingFixtures.push(path);
    current.set(path, bytes);
  }
}
const files = [...(schemaArrived ? [] : [schema]), ...missingLeaves, ...missingFixtures];
for (const path of identicalArrivals) {
  const output = join(stage, "tree", path);
  if (existsSync(output)) assert.deepEqual(readFileSync(output), readFileSync(path));
}
for (const path of identicalArrivals) {
  rmSync(join(stage, "tree", path), {force: true});
  delete manifest.bases[path];
}
for (const path of files) {
  const output = resolve(stage, "tree", path);
  assert.ok(output.length < 256 && !relative(join(stage, "tree"), output).startsWith(".."));
  mkdirSync(dirname(output), {recursive: true});
  writeFileSync(output, current.get(path)!);
}
for (const path of [...missingLeaves, ...missingFixtures]) manifest.bases[path] = null;
manifest.title = "Restore the received browser custody dependency closure";
writeFileSync(manifestPath, JSON.stringify(manifest, null, 2));
console.log(JSON.stringify({stage, run, knownWriterRun, fixtureRun, secondFixtureRun, paths: files, identicalArrivals}));
