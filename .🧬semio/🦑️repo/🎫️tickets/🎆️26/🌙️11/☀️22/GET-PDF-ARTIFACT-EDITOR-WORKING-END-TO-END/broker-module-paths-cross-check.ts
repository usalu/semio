import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join, resolve, dirname } from "node:path";
import { pathToFileURL } from "node:url";
const [owner] = process.argv.slice(2);
const {readRustSourceClosureV1} = await import(pathToFileURL(resolve(owner)).href);
const fixture = JSON.parse(await readFile(new URL("./broker-module-path-cases.json", import.meta.url), "utf8"));
const samples = [];
for (const sample of fixture) {
  const root = resolve(import.meta.dir, "🗑️generated", "bpaths-ts", sample.id);
  for (const [file, text] of Object.entries(sample.files)) {
    const path = join(root, file);
    await mkdir(dirname(path), {recursive: true});
    await writeFile(path,text);
  }
  const sources = await readRustSourceClosureV1([join(root, sample.root)], root, [], path => readFile(path).catch(() => null), undefined, undefined, false);
  const reached = sources.filter(item => item.kind === "source").map(item => item.path).sort();
  samples.push({ id: sample.id, reached, pass: JSON.stringify(reached) === JSON.stringify(sample.reached) });
}
console.log(JSON.stringify(samples, null, 2));
assert.ok(samples.every(sample => sample.pass), "canonical scanner and declared closure differ");
