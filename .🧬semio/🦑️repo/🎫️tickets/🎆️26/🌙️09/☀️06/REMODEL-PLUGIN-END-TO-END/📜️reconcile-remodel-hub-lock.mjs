import assert from "node:assert/strict";
import { closeSync, openSync, readFileSync, renameSync, statSync, unlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [reference, temporary, lock = "🌎️hub/Cargo.lock"] = process.argv.slice(2);
assert.ok(reference && temporary, "Provide the governed reference root and a ticket-local temporary file.");
const fixture = await Bun.file(new URL("./🔣️remodel-cargo-closure.json", import.meta.url)).json();
assert.ok(fixture.locks.includes(lock) && lock !== fixture.workspace + "/Cargo.lock", "Select an attested consuming lock");
const live = readFileSync(lock, "utf8");
const referenceLock = readFileSync(join(reference, lock), "utf8");
const { mode, dev, ino } = statSync(lock);
const expected = {
  ...fixture.edges,
  ...(lock === "🌎️hub/Cargo.lock" ? {"semio-framework-3d-brep-representation": ["semio-framework-pack-json"]} : {}),
};

const chunks = source => source.split(/(?=^\[\[package\]\]\n)/mu);
const nameOf = part => /^name = "([^"]+)"$/mu.exec(part)?.[1];
const byName = source => {
  const result = new Map();
  for (const part of chunks(source)) {
    const name = nameOf(part);
    if (!name) continue;
    const matches = result.get(name) ?? [];
    matches.push(part);
    result.set(name, matches);
  }
  return result;
};
const exact = (index, name) => {
  const rows = index.get(name) ?? [];
  assert.equal(rows.length, 1, `Expected one unambiguous Cargo package: ${name}`);
  const row = Bun.TOML.parse(rows[0]).package[0];
  assert.ok(!row.source && !row.checksum, `Expected a first-party Cargo package: ${name}`);
  return [rows[0], row];
};
const original = byName(live);
const sealed = byName(referenceLock);
const required = new Map();
const changed = new Map();
const edges = [];
for (const [name, dependencies] of Object.entries(expected)) {
  const [part, row] = exact(original, name);
  const [, proof] = exact(sealed, name);
  const missing = dependencies.filter(dep => !row.dependencies.includes(dep));
  for (const dep of dependencies) {
    assert.ok(proof.dependencies.includes(dep), `Reference lacks authored edge: ${name} -> ${dep}`);
    const [dependency, referenceRow] = exact(sealed, dep);
    if (!original.has(dep)) required.set(dep, dependency);
    else assert.equal(exact(original, dep)[1].version, referenceRow.version);
  }
  if (missing.length === 0) continue;
  const list = [...row.dependencies, ...missing].sort().map(dep => ` "${dep}",\n`).join("");
  assert.match(part, /^dependencies = \[\n(?:[^\n]*\n)*?\]$/mu);
  const next = part.replace(/^dependencies = \[\n(?:[^\n]*\n)*?\]$/mu, `dependencies = [\n${list}]`);
  const parsed = Bun.TOML.parse(next).package[0];
  assert.deepEqual(parsed, { ...row, dependencies: [...row.dependencies, ...missing].sort() });
  changed.set(name, next);
  edges.push({ name, added: missing });
}
let source = live;
if (changed.size || required.size) {
  const [header, ...records] = chunks(live);
  const entries = [...required].sort(([a],[b]) => a < b ? -1 : a > b ? 1 : 0);
  const restored = [];
  for (const part of records) {
    const name = nameOf(part);
    assert.ok(name, "Missing Cargo package name.");
    while (entries.length && entries[0][0] < name) restored.push(entries.shift()[1]);
    restored.push(changed.get(name) ?? part);
  }
  source = header + restored.join("") + entries.map(([, part]) => part).join("");
  const reconciled = byName(source);
  for (const [name, deps] of Object.entries(expected)) {
    const [, row] = exact(reconciled, name);
    for (const dep of deps) {
      assert.ok(row.dependencies.includes(dep));
      exact(reconciled, dep);
    }
  }
  const handle = openSync(temporary, "wx", mode & 0o777);
  try {
    try { writeFileSync(handle, source); } finally { closeSync(handle); }
    const check = statSync(lock);
    assert.ok(check.dev === dev && check.ino === ino && readFileSync(lock, "utf8") === live, "A concurrent write changed the live lock.");
    renameSync(temporary, lock);
  } finally {
    try { unlinkSync(temporary); } catch (error) { if (error.code !== "ENOENT") throw error; }
  }
}
console.log(JSON.stringify({lock, reference, changed: edges, addedPackages: [...required.keys()]}));
