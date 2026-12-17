import assert from "node:assert/strict";
import { existsSync, linkSync, mkdirSync, readFileSync, renameSync, statSync, unlinkSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { build } from "./aligned-checkpoint-v2-bundle.ts";
import { buildCancellation } from "./cancel-publication-race-candidate.ts";

const generated = join(import.meta.dir, "🗑️generated");
const digest = (value: string | Uint8Array) => new Bun.CryptoHasher("sha256").update(value).digest("hex");
const current = (path: string) => existsSync(path) ? digest(readFileSync(path)) : null;
const changes = new Map<string, { before: string | null; after: string }>();
const add = (path: string, before: string | null, after: string) => {
  assert(!changes.has(path), "Repeated source path " + path);
  assert(resolve(path).length <= 256, "Source path exceeds the repository limit");
  assert.equal(current(path), before === null ? null : digest(before), "Shared source changed " + path);
  changes.set(path, { before, after });
};
const replace = (text: string, needle: string, value: string) => {
  assert.equal(text.split(needle).length, 2, "Renderer source anchor changed");
  return text.replace(needle, value);
};

const bundle = await build();
assert.equal(bundle.changed.size, 6);
for (const [path, content] of bundle.changed) {
  const pointer = bundle.originals.get(path);
  assert(pointer && bundle.expected.get(path) === digest(pointer), "Missing exact V2 base " + path);
  add(path, pointer, content);
}
const native = await buildCancellation();
assert.equal(digest(native.green), "ef1c4dac85c5f4526055c4813d3fd94ae39423f532a4412c85fc9aee1d3a452a");
add(native.path, native.original, native.green);
add(native.fixturePath, null, native.fixture);

const renderer = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts";
const base = readFileSync(renderer, "utf8");
assert.equal(digest(base), "50ed82f29b3389ecc10649cdab46605965b2f66f7beaeafa43e5d490cc0755de");
const stage = readFileSync(join(import.meta.dir, "late-cancel-renderer-stage.ts"), "utf8");
const literal = (name: string) => {
  const match = stage.match(new RegExp("const " + name + "='([^']*)';"));
  assert(match, "Missing renderer candidate anchor " + name);
  return match[1]!;
};
const insertion = stage.match(/const insertion=`([\s\S]*?)`;/);
assert(insertion, "Missing reviewed renderer candidate change");
const anchor = literal("anchor");
const next = replace(replace(base, literal("from"), literal("to")), anchor, insertion[1] + anchor);
assert.equal(digest(next), "849bbca8a5bd73f1242ace7f8a0d61c6669bdc4ac5ddff74d3cf48a9b10dd53c");
add(renderer, base, next);

const rows = [...changes].map(([path, value]) => ({
  path, ...value, base: value.before === null ? null : digest(value.before), sha256: digest(value.after),
}));
assert.equal(rows.length, 9);
console.log("Verified exact current bases and candidate bytes for", rows.length, "paths");
if (!process.argv.includes("--apply")) process.exit(0);

const proof = await Bun.file(join(generated, "aligned16-v3-release-proof.json")).json();
assert.equal(proof.candidate, "aligned16-v3");
assert.equal(proof.port, 6195);
assert.equal(current(proof.receipt), proof.receiptSha256, "V3 build receipt changed");
assert.equal(current(proof.artifact), proof.artifactSha256, "V3 linked artifact changed");
assert.equal(proof.candidates.length, 5);
const receiptPaths = new Set<string>();
for (const { path, base, sha256 } of proof.candidates) {
  assert(!receiptPaths.has(path) && !path.includes("🧪️tests") && path !== renderer);
  receiptPaths.add(path);
  const own = rows.find(row => row.path === path);
  assert(own && own.base === base && own.sha256 === sha256, "Wrong compiler input " + path);
}
assert(receiptPaths.has(native.path));
assert.deepEqual(proof.fixture, { path: native.fixturePath, sha256: digest(native.fixture) });
const argv = (name: string) => process.argv.find(item => item.startsWith(name + "="))?.slice(name.length + 1);
const successfulRun = async (id: string | undefined, ...witnesses: string[]) => {
  assert(id && /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/.test(id), "Missing exact repository run");
  const directory = join(".cache/f/runs", id);
  const record = await Bun.file(join(directory, "run.json")).json();
  assert.equal(record.id, id);
  assert.equal(record.exitCode, 0, "V3 verification did not pass " + id);
  const output = await Bun.file(join(directory, "output.log")).text();
  for (const witness of witnesses) assert(output.includes(witness), "Missing V3 witness " + witness);
};
await successfulRun(argv("--package"), "[ALIGNED16 V3] Plain browser benchmark complete", "6195");
await successfulRun(argv("--cancel"), "[V3 128 CONTROL]", "\"kind\":\"false\"", "[V3 128 CONTROL] late cancellation and exact Bucket Undo/Redo passed", "\"origin\":\"http://127.0.0.1:6195\"");

await import("./check-aligned16-v3-preview.ts");

const stamp = Date.now() + "-" + process.pid;
const journal = join(generated, "aligned16-v3-live-" + stamp + ".json");
const recovery = JSON.stringify({ receipt: proof.receiptSha256, artifact: proof.artifactSha256, rows }) + "\n";
writeFileSync(journal, recovery, { flag: "wx" });
assert.equal(readFileSync(journal, "utf8"), recovery);
const staged = rows.map((row, index) => {
  const temporary = join(generated, "v3-" + stamp + "-" + index);
  const mode = row.before === null ? 0o666 : statSync(row.path).mode & 0o777;
  writeFileSync(temporary, row.after, { flag: "wx", mode });
  assert.equal(current(temporary), row.sha256, "Prepared source changed " + row.path);
  return { ...row, temporary };
});
for (const { path, base, temporary, sha256 } of staged) {
  assert.equal(current(path), base, "Shared source changed before replacement " + path);
  if (base === null) {
    mkdirSync(dirname(path), { recursive: true });
    linkSync(temporary, path);
    unlinkSync(temporary);
  } else {
    renameSync(temporary, path);
  }
  assert.equal(current(path), sha256, "Live source verification failed " + path);
}
console.log("Verified V3 live source and recovery bundle", relative(process.cwd(), journal));
