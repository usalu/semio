import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";

type LockedPackage = { name: string; version: string; source?: string; checksum?: string };
const [canonicalPath, detachedPath] = process.argv.slice(2);
assert.ok(canonicalPath && detachedPath, "provide the canonical and detached lockfiles");
const packages = async (path: string) => {
  const contents = Bun.TOML.parse(await readFile(resolve(path), "utf8")) as { package: LockedPackage[] };
  return contents.package;
};
const identity = (item: LockedPackage) => JSON.stringify([item.name, item.version, item.source, item.checksum]);
const [canonical, detached] = await Promise.all([packages(canonicalPath), packages(detachedPath)]);
const pinned = new Set(canonical.map(identity));
const differences = detached.filter(item => !pinned.has(identity(item)));
assert.deepEqual(differences, [], "the detached package closure must use only canonical locked identities");
console.log(JSON.stringify({ canonicalPackages: canonical.length, detachedPackages: detached.length, differences: differences.length }));
