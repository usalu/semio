/** 🔎️ Rechecks the exact dynamic compiler reads and directory rosters from the retained Layout attempt. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { lstat, readFile, readdir, realpath } from "node:fs/promises";
import { basename, isAbsolute, join, relative, sep } from "node:path";
import Ajv from "ajv";
import resourceReadSchema from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️resources/🧬️schema/🔣️.json" with { type: "json" };
import { compilerWrittenV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔏️key/🔗️sources/🟦️.ts";
import { parseDepInfoV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔏️key/🟦️.ts";

const [source, compilerLane, report] = process.argv.slice(2);
assert.ok(isAbsolute(source) && isAbsolute(compilerLane) && isAbsolute(report));
assert.equal(await realpath(source), source);
const within = (root, path) => {
  const suffix = relative(root, path);
  return suffix !== ".." && !suffix.startsWith(".."+sep) && !isAbsolute(suffix);
};
const text = await readFile(report, "utf8");
const refused = /unmapped-path dependency ([^)\r\n]+\/observation\.json)/u.exec(text)?.[1];
assert.ok(refused && compilerWrittenV1(refused));
assert.ok(within(join(compilerLane, "semio-compiler-resources"), refused));
const compiledRoot = join(compilerLane, "wasm32-wasip2/release/build/semio-s-artifact-layout-layout-mutations");
const depInfo = [];
for (const generation of await readdir(compiledRoot)) {
  const directory = join(compiledRoot, generation, "out");
  for (const name of (await readdir(directory)).filter(name => name.endsWith(".d"))) {
    const raw = await readFile(join(directory, name), "utf8");
    const dependencies = parseDepInfoV1(raw).dependencies;
    if (dependencies.includes(refused)) depInfo.push(dependencies);
  }
}
assert.ok(depInfo.length > 0);

const info = await lstat(refused);
assert.ok(info.isFile() && info.size > 0 && info.size < 2 * 1024 * 1024);
const observation = JSON.parse(await readFile(refused, "utf8"));
assert.deepEqual([observation.version, observation.kind, observation.completed, observation.caller.crate],
  [1, "compiler-resource", true, "semio_s_artifact_layout_layout_mutations"]);
assert.ok(observation.resources.length > 0 && observation.resources.length < 4096);
const verifyRead = new Ajv().compile(resourceReadSchema);
const reads = new Set(), files = new Set(), directories = new Set();
const kind = entry => entry.isDirectory() ? "directory" : entry.isFile() ? "file" : "unsupported";
const normalized = rows => rows.sort(([a], [b]) => Number(a > b) - Number(a < b));

for (const resource of observation.resources) {
  assert.ok(isAbsolute(resource.path) && within(source, resource.path), resource.path);
  assert.equal(await realpath(resource.path), resource.path);
  if (resource.kind === "read") {
    assert.ok(verifyRead(resource), JSON.stringify(verifyRead.errors));
    const info = await lstat(resource.path);
    assert.ok(info.isFile() && info.size === resource.bytes && info.size < 4 * 1024 * 1024);
    const bytes = await readFile(resource.path);
    assert.equal(createHash("sha256").update(bytes).digest("hex"), resource.sha256, resource.path);
    reads.add(resource.path);
    files.add(resource.path);
  } else {
    assert.equal(resource.kind, "directory");
    directories.add(resource.path);
    const expected = resource.entries.map(entry => {
      const name = basename(entry.path);
      assert.equal(join(resource.path, name), entry.path);
      assert.equal(entry.symlinkTarget, null);
      assert.ok(entry.kind === "file" || entry.kind === "directory");
      (entry.kind === "directory" ? directories : files).add(entry.path);
      return [name, entry.kind];
    });
    const actual = (await readdir(resource.path, { withFileTypes: true })).map(entry => [entry.name, kind(entry)]);
    assert.deepEqual(normalized(actual), normalized(expected), resource.path);
  }
}
const filesMissingFromDepInfo = [...files].filter(path => !depInfo.some(dependencies => dependencies.includes(path)));
console.log(JSON.stringify({ compilerReadRecords: observation.resources.filter(row => row.kind === "read").length,
  uniqueReads: reads.size, directoryRecords: observation.resources.filter(row => row.kind === "directory").length,
  directories: directories.size, files: files.size, filesMissingFromDepInfo: filesMissingFromDepInfo.length,
  matchingDependencyFiles: depInfo.length, rejectedPathIsCompilerOutput: true }));
