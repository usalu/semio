import fs from "node:fs";
import path from "node:path";
import assert from "node:assert/strict";
const start = path.resolve(process.argv[2]);
const parse = file => Bun.TOML.parse(fs.readFileSync(file, "utf8"));
const read = file => ({ file, dir: path.dirname(file), manifest: parse(file) });
const local = (node, dependency, declaration) => {
  if (!declaration || typeof declaration !== "object") return null;
  let base = node.dir;
  let value = declaration;
  if (value.workspace) {
    if (node.manifest.package.workspace) base = path.resolve(base, node.manifest.package.workspace);
    else {
      while (base !== path.dirname(base)) {
        const candidate = path.join(base, "Cargo.toml");
        if (fs.existsSync(candidate) && parse(candidate).workspace) break;
        base = path.dirname(base);
      }
    }
    value = parse(path.join(base, "Cargo.toml")).workspace?.dependencies?.[dependency];
  }
  return value?.path ? path.resolve(base, value.path, "Cargo.toml") : null;
};
const linked = node => [node.manifest.dependencies, node.manifest["build-dependencies"],
  ...Object.values(node.manifest.target ?? {}).flatMap(target => [target.dependencies, target["build-dependencies"]])]
  .flatMap(group => Object.entries(group ?? {}).map(([dependency, declaration]) => local(node, dependency, declaration)).filter(Boolean));
if (process.argv[3]) {
  const forbidden = path.resolve(process.argv[3]);
  const visited = new Set([start]);
  const pending = [read(start)];
  for (const node of pending) for (const dep of linked(node)) {
    assert.notEqual(dep, forbidden, `Forbidden edge through ${node.manifest.package.name}`);
    if (!visited.has(dep)) { assert.ok(fs.existsSync(dep), `Missing ${dep}`); visited.add(dep); pending.push(read(dep)); }
  }
  console.log({ localDependencyClosure: visited.size, reachesForbidden: false });
  process.exit(0);
}
const transfer = read(start);
const operations = linked(transfer).map(read).find(node => node.manifest.package.name === "semio-s-artifact-sourcing-curation-operations");
assert.ok(operations, "The canonical operation authority must be a direct dependency");
const visited = new Set([operations.file]);
const pending = [operations];
for (const node of pending) {
  for (const dep of linked(node)) {
    assert.notEqual(dep, start, `Transfer cycle through ${node.manifest.package.name}`);
    if (visited.has(dep)) continue;
    assert.ok(fs.existsSync(dep), `Missing ${dep} from ${node.file}`);
    visited.add(dep);
    pending.push(read(dep));
  }
}
console.log({ localOperationsDependencyClosure: visited.size, reachesTransfer: false });
