import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
const root = new URL("../../../../../../../", import.meta.url);
const { cargoWorkspaceForManifest, cargoWorkspaceMembers } = await import(new URL("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts", root));
const directory = fileURLToPath(root);
for (const path of [
  "🌎️hub/Cargo.toml",
  "🌎️hub/🧩️compositions/📑️tender/🧩️component/📦️packages/🦀️rust/Cargo.toml",
  "🌎️hub/🧩️compositions/📏️layout/🧩️component/📦️packages/🦀️rust/Cargo.toml",
  "🌎️hub/🧩️compositions/📑️tender/📦️packages/🦀️rust/Cargo.toml",
]) {
  const owner = cargoWorkspaceForManifest(directory, path);
  console.log(path, "→", owner.manifest);
  assert.equal(owner.manifest, "🌎️hub/Cargo.toml");
}

for (const [family, name] of [
  ["gaeb","semio-tender-gaeb"], ["onorm","semio-tender-onorm"],
  ["sia","semio-tender-sia"], ["tendering","semio-tendering"],
]) {
  const manifest = `✏️s/🔌️plugins/📑️tender/🗿️artifacts/${family}/📦️packages/🦀️rust/Cargo.toml`;
  const owner = cargoWorkspaceForManifest(directory, manifest);
  assert.equal(owner.manifest, manifest);
  assert.deepEqual(cargoWorkspaceMembers(directory, owner).map(pkg => [pkg.name, pkg.manifest]), [[name, manifest]]);
  console.log(name, "has exact authored member authority");
}
