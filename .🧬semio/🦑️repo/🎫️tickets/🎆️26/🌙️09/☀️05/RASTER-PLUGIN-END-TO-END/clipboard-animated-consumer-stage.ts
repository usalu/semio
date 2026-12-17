import assert from "node:assert/strict";
import { mkdir, readFile, rename, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { buildPasteAnimatedPublication } from "./clipboard-animated-publication-candidate.ts";
import { sha } from "./apng-static-policy-bundle.ts";

const stage = join(import.meta.dir, "🗑️generated", "cq");
const changes = await buildPasteAnimatedPublication();
assert.equal(changes.size,5);
const rows = await Promise.all([...changes].map(async ([path, source]) => {
  const original = await readFile(path, "utf8");
  const destination = resolve(stage, "tree", path);
  const temporary = join(dirname(destination), ".s");
  assert(destination.length <= 256 && temporary.length <= 256, "Stage path exceeds the repository path limit " + path);
  return { path, base: sha(original), original, candidate: sha(source), source, destination, temporary };
}));
assert(rows.some(row => row.candidate === "862828a4a6c7009dd13e8b3753b301a46ae298dac395a11a1912270645b5e206"));
assert(rows.some(row => row.candidate === "ac250a43d0d3d4d6554c58c7959ac156912afb1f5f30e811ddc55a936ff4dd2f"));
if (!process.argv.includes("--prepare")) {
  for (const { path, base, candidate, destination } of rows) console.log({ path, base, candidate, characters: destination.length });
  process.exit(0);
}

await mkdir(stage);
for (const { path, base, original, destination, temporary } of rows) {
  assert.equal(sha(await readFile(path, "utf8")), base, "Shared preimage changed " + path);
  await mkdir(dirname(destination), { recursive: true });
  await writeFile(temporary, original, { flag: "wx" });
  await rename(temporary, destination);
}
const checkout = Bun.spawn(["repo","land","checkout",stage,...rows.map(row=>row.path)], {
  env: { ...Bun.env, SEMIO_LANGUAGE: "en" }, stdin: "ignore", stdout: "inherit", stderr: "inherit",
});
assert.equal(await checkout.exited, 0, "Stage checkout did not complete");
const manifest = await Bun.file(join(stage, "stage.json")).json();
for (const { path, base, candidate, source, destination, temporary } of rows) {
  assert.equal(manifest.bases[path], base, "Stage admitted a different preimage " + path);
  assert.equal(sha(await readFile(join(stage,"base",base), "utf8")), base, "Stage preimage readback changed " + path);
  assert.equal(sha(await readFile(destination, "utf8")), base, "Stage source changed " + path);
  assert.equal(sha(await readFile(path, "utf8")), base, "Shared source changed " + path);
  await writeFile(temporary, source, { flag: "wx" });
  await rename(temporary, destination);
  assert.equal(sha(await readFile(destination, "utf8")), candidate, "Candidate readback changed " + path);
}
console.log("Prepared five source-bound Paste candidates without modifying live files", stage);
