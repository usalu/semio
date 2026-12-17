import { dirname, join } from "node:path";

const root = process.cwd();
const { cargoWorkspaceForManifest, cargoWorkspaceMembers, cargoDeclaredPackageSelectionsV1 } = await import(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts"));
for (const manifest of process.argv.slice(2)) {
  const owner = cargoWorkspaceForManifest(root, manifest);
  const members = cargoWorkspaceMembers(root, owner, undefined, dirname(manifest));
  console.log(JSON.stringify({manifest, workspace: owner.manifest, members}));
  const name = members[0]?.name;
  if (name) console.log(JSON.stringify({declared: cargoDeclaredPackageSelectionsV1(root, owner.manifest, [name])}));
}
