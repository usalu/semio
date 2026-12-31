import assert from "node:assert/strict";
import { readFile, realpath } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { parse } from "@iarna/toml";
const root = resolve(import.meta.dir, "../../../../../../..");
const hub = join(root, "🌎️hub");
const owner = join(hub, "🧩️compositions/📕️norm/📦️packages/🦀️rust/Cargo.toml");
const fixture = JSON.parse(await readFile(new URL("./🔣️norm-composition-dependencies.json", import.meta.url), "utf8"));
const frozen = process.argv[2] ? parse(await readFile(process.argv[2], "utf8")) : undefined;
const ownerDoc = parse(await readFile(owner, "utf8"));
for (const row of fixture.dependencies) {
  if (frozen) { assert.equal(frozen.workspace.dependencies[row.name].path, row.workspacePath, row.name); assert.deepEqual(Object.keys(frozen.workspace.dependencies[row.name]), ["path"], row.name); }
  const spec = ownerDoc.dependencies[row.name];
  assert.ok(spec && typeof spec.path === "string" && spec.workspace === undefined, row.name);
  const actual = await realpath(resolve(dirname(owner), spec.path));
  const expected = await realpath(join(hub, row.workspacePath));
  assert.equal(actual, expected, row.name);
  const target = parse(await readFile(join(actual, "Cargo.toml"), "utf8"));
  assert.equal(spec.package ?? row.name, target.package.name, row.name);
  assert.deepEqual(Object.keys(spec).sort(), ["path"], row.name);
}
const list = Bun.spawnSync(["rg", "--files", "-g", "Cargo.toml", hub]);
assert.equal(list.exitCode, 0);
for (const path of list.stdout.toString().trim().split("\n")) {
  const doc = parse(await readFile(path, "utf8")); if (!doc.package) continue;
  const sections = [doc.dependencies, doc["dev-dependencies"], doc["build-dependencies"], ...Object.values(doc.target ?? {}).flatMap(target => [target.dependencies, target["dev-dependencies"], target["build-dependencies"]])];
  for (const row of fixture.dependencies) for (const section of sections) if (section?.[row.name]) assert.equal(await realpath(path), await realpath(owner), `unexpected consumer ${row.name}: ${path}`);
}
console.log("Eight direct norm paths match the neutral closure and sole live consumer.");
