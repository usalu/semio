import assert from "node:assert/strict";
import { closeSync, openSync, readFileSync, renameSync, statSync, unlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [reference, temporaryRoot] = process.argv.slice(2);
assert.ok(reference && temporaryRoot);
const { targets } = await Bun.file(new URL("./🔣️remodel-cargo-closure.json", import.meta.url)).json();
const dependencyHeader = /^\[dependencies\]\r?\n/mu;
function dependencyBody(source) {
  const match = dependencyHeader.exec(source);
  assert.ok(match, "Missing authored dependency table.");
  const start = match.index + match[0].length;
  const next = /^\[/mu.exec(source.slice(start));
  const end = next ? start + next.index : source.length;
  return { start, end, rows: source.slice(start, end).split(/\r?\n/u) };
}
for (const [index, { manifest, runtime = [] }] of targets.entries()) {
  const before = readFileSync(manifest, "utf8");
  const parsed = Bun.TOML.parse(before);
  const missing = runtime.filter(name => !Object.hasOwn(parsed.dependencies, name));
  if (!missing.length) continue;
  const referenceSource = readFileSync(join(reference, manifest), "utf8");
  const proof = Bun.TOML.parse(referenceSource);
  assert.equal(parsed.package.name, proof.package.name);
  const { rows: declarations } = dependencyBody(referenceSource);
  const { start, end, rows } = dependencyBody(before);
  for (const name of missing) {
    assert.ok(Object.hasOwn(proof.dependencies, name), `Missing reference scheme: ${name}`);
    const value = declarations.find(row => row.startsWith(name + " = "));
    assert.ok(value, `Missing exact reference declaration: ${name}`);
    const at = rows.findIndex(row => row.includes(" = ") && !row.startsWith("#") && row.split(" = ")[0] > name);
    if (at >= 0) rows.splice(at, 0, value);
    else {
      const afterLast = rows.findLastIndex(row => row.includes(" = ")) + 1;
      rows.splice(afterLast, 0, value);
    }
    parsed.dependencies[name] = proof.dependencies[name];
  }
  const after = before.slice(0, start) + rows.join(before.includes("\r\n") ? "\r\n" : "\n") + before.slice(end);
  assert.deepEqual(Bun.TOML.parse(after), parsed);
  const { dev, ino, mode } = statSync(manifest);
  const temporary = join(temporaryRoot, `runtime-dependencies-${process.pid}-${index}.tmp`);
  const file = openSync(temporary, "wx", mode & 0o777);
  try {
    try { writeFileSync(file, after); } finally { closeSync(file); }
    const check = statSync(manifest);
    assert.ok(check.dev === dev && check.ino === ino && readFileSync(manifest, "utf8") === before, "Concurrent manifest edit.");
    renameSync(temporary, manifest);
  } finally {
    try { unlinkSync(temporary); } catch (error) { if (error.code !== "ENOENT") throw error; }
  }
  console.log(JSON.stringify({ manifest, restored: missing }));
}
