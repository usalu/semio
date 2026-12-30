import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createRequire } from "node:module";
import { mkdtemp, mkdir, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { test } from "node:test";
import { sealRows, makeTwoPassWitness, verifyTwoPassWitness } from "./offline-two-pass-witness.mjs";
import { snapshotSite } from "./static-site-seal.mjs";

const read = async name => JSON.parse(await readFile(new URL(name, import.meta.url), "utf8"));
const cases = await read("offline-two-pass-cases.json"), schema = await read("offline-two-pass-cases.schema.json"), authority = await read("offline-release-authority-cases.json");
const validate = new (createRequire(import.meta.url)("ajv"))().compile(schema);
const hash = value => createHash("sha256").update(value).digest("hex"), data = value => new TextEncoder().encode(value);
function inputs() {
  const record = authority.records[cases.sourceRecord], baseFiles = new Map();
  for (const [url, body] of Object.entries(record.files)) if (url !== "/") baseFiles.set(url.slice(1).split("/").map(decodeURIComponent).join("/"), data(body));
  const baseSeal = sealRows(baseFiles, record.inventory.captureSha256);
  const { generation: _, ...payload } = structuredClone(record.inventory);
  payload.siteSha256 = baseSeal.sha256;
  const inventory = { ...payload, generation: hash(JSON.stringify(payload)) };
  return { baseFiles, expectedBaseSeal: baseSeal, inventory, token: cases.token, origin: cases.origin, workerRevision: cases.workerRevisions[0] };
}
const base64 = map => Object.fromEntries([...map].map(([path, body]) => [path, Buffer.from(body).toString("base64")]));
const suffix = (w, name) => [...w.bootstrap.keys()].find(path => path.endsWith("/" + name));

test("deterministic separate worker keeps inventory bound to S0 and yields independent S1", async () => {
  assert.ok(validate(cases), JSON.stringify(validate.errors));
  const input = inputs(), witness = await makeTwoPassWitness(input), repeated = await makeTwoPassWitness(input), expected = structuredClone(witness);
  assert.deepEqual(witness, repeated);
  assert.deepEqual(await verifyTwoPassWitness({ baseFiles: input.baseFiles, witness, expected }), witness.finalSeal);
  assert.equal(witness.inventory.siteSha256, witness.baseSeal.sha256);
  assert.notEqual(witness.finalSeal.sha256, witness.baseSeal.sha256);
  const alternate = await makeTwoPassWitness({ ...input, workerRevision: cases.workerRevisions[1] });
  assert.deepEqual(alternate.inventory, witness.inventory); assert.deepEqual(alternate.head, witness.head);
  assert.notEqual(alternate.finalSeal.sha256, witness.finalSeal.sha256);
  const oracle = fileURLToPath(new URL("offline-two-pass-oracle.py", import.meta.url));
  const payload = { base: base64(input.baseFiles), bootstrap: base64(witness.bootstrap), baseSeal: witness.baseSeal, inventory: witness.inventory, version: witness.version, head: witness.head, finalSeal: witness.finalSeal, workerRevision: input.workerRevision };
  const run = spawnSync("repo", ["tools", "exec", "--light", "python", "--", oracle], { input: JSON.stringify(payload), encoding: "utf8" });
  assert.equal(run.status, 0, run.stderr);
  const line = run.stdout.split("\n").find(value => value.startsWith('{"base"')); assert.ok(line, run.stdout);
  assert.deepEqual(JSON.parse(line), { base: witness.baseSeal.sha256, generation: witness.inventory.generation, final: witness.finalSeal.sha256 });
  const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url)), dir = await mkdtemp(join(generated, "two-pass-"));
  try {
    const final = new Map([...input.baseFiles, ...witness.bootstrap]);
    for (const [path, bytes] of final) { const target = join(dir, path); await mkdir(dirname(target), { recursive: true }); await writeFile(target, bytes); }
    assert.deepEqual(await snapshotSite(dir, witness.baseSeal.captureSha256), witness.finalSeal);
    for (const graph of witness.graphReceipt) { const checked = spawnSync("repo", ["tools", "exec", "--light", "node", "--", "--check", join(dir, graph.path)], { encoding: "utf8" }); assert.equal(checked.status, 0, checked.stderr); }
  } finally { await rm(dir, { recursive: true, force: true }); }
});

test("tampering, namespace collisions and S1 feedback are refused at the proper boundary", async () => {
  const input = inputs(), witness = await makeTwoPassWitness(input), expected = structuredClone(witness);
  const alteredBase = new Map(input.baseFiles); alteredBase.set("index.html", data("changed"));
  await assert.rejects(verifyTwoPassWitness({ baseFiles: alteredBase, witness, expected }), /base boundary/);
  await assert.rejects(makeTwoPassWitness({ ...input, baseFiles: alteredBase }), /base seal changed/);
  const altered = async (change, pattern) => { const candidate = structuredClone(witness); change(candidate); await assert.rejects(verifyTwoPassWitness({ baseFiles: input.baseFiles, witness: candidate, expected }), pattern); };
  await altered(value => { value.inventory.siteSha256 = "0".repeat(64); }, /authority boundary/);
  await altered(value => { value.head.token = "102"; }, /authority boundary/);
  await altered(value => { value.bootstrap.set(suffix(value, "inventory.json"), data("changed")); }, /bootstrap bytes/);
  await altered(value => { value.bootstrap.set(suffix(value, "version.json"), data("changed")); }, /bootstrap bytes/);
  await altered(value => { value.bootstrap.set("semio-origin-worker.js", data("changed")); }, /worker graph/);
  await altered(value => { value.bootstrap.set(suffix(value, "worker.js"), data("changed")); }, /worker graph/);
  await altered(value => { value.bootstrap.set("__semio_release__/unowned.js", data("changed")); }, /bootstrap inventory/);
  await altered(value => { value.finalSeal.sha256 = "0".repeat(64); }, /final boundary/);
  const collision = new Map(input.baseFiles); collision.set("semio-origin-worker.js", data("old"));
  await assert.rejects(makeTwoPassWitness({ ...input, baseFiles: collision, expectedBaseSeal: sealRows(collision, input.expectedBaseSeal.captureSha256) }), /namespace collision/);
  const reference = new Map(input.baseFiles); reference.set("other.txt", data("/__semio_release__/dependency.js"));
  await assert.rejects(makeTwoPassWitness({ ...input, baseFiles: reference, expectedBaseSeal: sealRows(reference, input.expectedBaseSeal.captureSha256) }), /references bootstrap/);
  const invalid = structuredClone(input.inventory); invalid.siteSha256 = witness.finalSeal.sha256;
  await assert.rejects(makeTwoPassWitness({ ...input, inventory: invalid }), /inventory base seal/);
  const moving = inputs(), pending = makeTwoPassWitness(moving); moving.baseFiles.set("index.html", data("changed while building"));
  await assert.rejects(pending, /changed during build/);
});
