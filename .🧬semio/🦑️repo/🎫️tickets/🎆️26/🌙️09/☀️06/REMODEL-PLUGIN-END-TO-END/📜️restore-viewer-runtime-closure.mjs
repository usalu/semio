import assert from "node:assert/strict";
import { readFileSync, renameSync, statSync, unlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [generated] = process.argv.slice(2);
assert.ok(generated);
const fixture = await Bun.file(new URL("./🔣️remodel-cargo-closure.json", import.meta.url)).json();
const viewer = "semio-s-artifact-remodel-remodeling-viewer";
const expected = fixture.edges[viewer];
const target = fixture.targets.find(row => row.manifest.includes("/👁️viewer/"));
assert.deepEqual(target.runtime, expected);
const workspace = Bun.TOML.parse(readFileSync(join(fixture.workspace, "Cargo.toml"), "utf8")).workspace;
const manifestSource = readFileSync(target.manifest, "utf8");
const manifest = Bun.TOML.parse(manifestSource);
assert.equal(manifest.package.name, viewer);
let authored = manifestSource;
for (const [name, after] of expected.map(name => [name, name === "semio-framework-pixels"
  ? "semio-framework-pack-json" : "semio-s-artifact-remodel-remodeling-mutations"])) {
  assert.ok(workspace.dependencies[name]?.path, `Missing first-party workspace declaration: ${name}`);
  const current = manifest.dependencies[name];
  if (current) { assert.equal(current.workspace, true); continue; }
  const anchor = after + " = { workspace = true }\n";
  assert.ok(authored.includes(anchor));
  authored = authored.replace(anchor, anchor + name + " = { workspace = true }\n");
  manifest.dependencies[name] = { workspace: true };
}
assert.deepEqual(Bun.TOML.parse(authored), manifest);
const changes = [{ path: target.manifest, before: manifestSource, after: authored }];
for (const file of fixture.locks) {
  const before = readFileSync(file, "utf8");
  const parsed = Bun.TOML.parse(before);
  const pkg = parsed.package.filter(row => row.name === viewer);
  assert.equal(pkg.length, 1, file);
  const [record] = pkg;
  const missing = expected.filter(name => !record.dependencies.includes(name));
  for (const name of missing) assert.equal(parsed.package.filter(row => row.name === name && !row.source).length, 1, file + " " + name);
  if (!missing.length) continue;
  record.dependencies = [...record.dependencies, ...missing].sort();
  const parts = before.split(/(?=^\[\[package\]\]\n)/mu);
  const index = parts.findIndex(part => part.startsWith(`[[package]]\nname = "${viewer}"\n`));
  assert.ok(index > 0, file);
  const block = /^dependencies = \[\n(?:[^\n]*\n)*?\]$/mu;
  assert.match(parts[index], block, file);
  parts[index] = parts[index].replace(block, "dependencies = [\n" + record.dependencies.map(dep => ` "${dep}",\n`).join("") + "]");
  const after = parts.join("");
  assert.deepEqual(Bun.TOML.parse(after), parsed);
  changes.push({ path: file, before, after });
}
const prepared = [];
try {
  for (const row of changes.filter(row => row.before !== row.after)) {
    const { dev, ino, mode } = statSync(row.path);
    const temporary = join(generated, `viewer-runtime-${process.pid}-${prepared.length}.tmp`);
    writeFileSync(temporary, row.after, { flag: "wx", mode: mode & 0o777 });
    prepared.push({ ...row, dev, ino, temporary });
  }
  for (const row of prepared) {
    const { dev, ino } = statSync(row.path);
    assert.ok(dev === row.dev && ino === row.ino && readFileSync(row.path, "utf8") === row.before, "A concurrent edit changed " + row.path);
  }
  for (const row of prepared) renameSync(row.temporary, row.path);
} finally {
  for (const { temporary } of prepared) {
    try { unlinkSync(temporary); } catch (error) { if (error.code !== "ENOENT") throw error; }
  }
}
console.log(JSON.stringify({ viewer, runtime: expected, changed: prepared.map(row => row.path) }));
