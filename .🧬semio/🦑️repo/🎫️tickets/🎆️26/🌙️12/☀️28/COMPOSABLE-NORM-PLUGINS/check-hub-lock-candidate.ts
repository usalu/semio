import assert from "node:assert/strict";

type PackageRecord = {
  name: string;
  version: string;
  source?: string;
  checksum?: string;
  dependencies?: string[];
};

const [baselinePath, candidatePath, livePath] = Bun.argv.slice(2);
assert(baselinePath && candidatePath && livePath, "Expected baseline, candidate and live Cargo lockfile paths");
const [baseline, candidate, live] = await Promise.all([baselinePath, candidatePath, livePath].map(path => Bun.file(path).text()));
assert.equal(live, baseline, "The live lockfile changed after the candidate was seeded");
const packages = (lock: string) => {
  const parsed = Bun.TOML.parse(lock) as { package: PackageRecord[] };
  const keyed = new Map(parsed.package.map(row => [JSON.stringify([row.name, row.version, row.source ?? null]), row]));
  assert.equal(keyed.size, parsed.package.length, "Duplicate Cargo package identity");
  return keyed;
};
const before = packages(baseline);
const after = packages(candidate);
const added = [];
const removed = [];
const dependencies = [];
const pinChanges = [];
for (const [id, row] of before) {
  const replacement = after.get(id);
  if (!replacement) removed.push(id);
  if (row.source && (!replacement || replacement.checksum !== row.checksum)) pinChanges.push(id);
  if (!replacement) continue;
  const oldDependencies = new Set(row.dependencies);
  const newDependencies = new Set(replacement.dependencies);
  const addedEdges = [...newDependencies].filter(dependency => !oldDependencies.has(dependency));
  const removedEdges = [...oldDependencies].filter(dependency => !newDependencies.has(dependency));
  if (addedEdges.length || removedEdges.length) dependencies.push({ package: id, added: addedEdges, removed: removedEdges });
}
for (const [id, row] of after) {
  if (before.has(id)) continue;
  added.push(id);
  if (row.source) pinChanges.push(id);
}
console.log(JSON.stringify({ added, removed, dependencies, pinChanges }, null, 2));
assert.equal(pinChanges.length, 0, "Cargo changed external package identities or checksums");
