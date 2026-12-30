import assert from "node:assert/strict";
import { dirname, relative, resolve } from "node:path";
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";

const root = process.cwd();
const repoCargo = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts";
const engine = "✏️s/🔌️plugins/🔊️acoustic/🔨️modules/🧮️simulation/📦️packages/🦀️rust/Cargo.toml";
const host = "🌎️hub/🧩️compositions/🔊️acoustic/🧩️component/📦️packages/🦀️rust/Cargo.toml";
const { cargoWorkspaceForManifest, cargoWorkspaceMembers } = await import(pathToFileURL(resolve(root, repoCargo)).href);
const owner = cargoWorkspaceForManifest(root, engine);
const members = cargoWorkspaceMembers(root, owner);

assert.equal(owner.manifest, "✏️s/🔌️plugins/🔊️acoustic/Cargo.toml");
assert.deepEqual(members.map(({ manifest, name }) => ({ manifest, name })), [{ manifest: engine, name: "semio-acoustic-simulation" }]);
assert.equal(cargoWorkspaceForManifest(root, host).directory, "🌎️hub");
console.log("Acoustic simulation and Hub component have separate admitted Cargo owners.");

const parse = (manifest) => Bun.TOML.parse(readFileSync(resolve(root, manifest), "utf8"));
const ownerHost = cargoWorkspaceForManifest(root, host);
const workspace = parse(ownerHost.manifest).workspace.dependencies;
for (const [name, value] of Object.entries(parse(host).dependencies)) {
  const definition = value.workspace ? workspace[name] : value;
  assert.ok(definition?.path, name + " must resolve to an authored path");
  const scope = value.workspace ? ownerHost.manifest : host;
  const manifest = relative(root, resolve(root, dirname(scope), definition.path, "Cargo.toml")).replaceAll("\\", "/");
  const dependencyOwner = cargoWorkspaceForManifest(root, manifest);
  assert.ok(cargoWorkspaceMembers(root, dependencyOwner, undefined, dirname(manifest)).some((row) => row.manifest === manifest), name + " must be an admitted Cargo member");
}
console.log("Acoustic Hub dependency paths satisfy authored member authority.");
