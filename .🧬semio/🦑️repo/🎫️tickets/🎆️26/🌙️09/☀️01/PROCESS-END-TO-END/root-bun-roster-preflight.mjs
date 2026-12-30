import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";

const root = resolve(process.argv[2] ?? process.cwd());
const manifest = JSON.parse(await readFile(join(root, "package.json"), "utf8"));
const lock = JSON.parse((await readFile(join(root, "bun.lock"), "utf8")).replace(/,\s*([}\]])/g, "$1"));
const expected = new Set(manifest.workspaces);
const actual = new Set(Object.keys(lock.workspaces).filter(Boolean));
assert.deepEqual([...actual].filter(path => !expected.has(path)), []);
assert.deepEqual([...expected].filter(path => !actual.has(path)), []);
const packages = await Promise.all([...expected].map(async path => {
  const workspace = JSON.parse(await readFile(join(root, path, "package.json"), "utf8"));
  return { path, name: workspace.name };
}));
for (const { path, name } of packages) assert.equal(lock.workspaces[path].name, name, path);
const expectedLinks = Object.fromEntries(packages.map(({ path, name }) => [name, name + "@workspace:" + path]));
const actualLinks = Object.fromEntries(Object.entries(lock.packages)
  .map(([name, value]) => [name, value[0]])
  .filter(([, target]) => typeof target === "string" && target.includes("@workspace:")));
assert.deepEqual(actualLinks, expectedLinks);
console.log("Frozen Bun roster matches " + packages.length + " workspace manifests in " + root);
