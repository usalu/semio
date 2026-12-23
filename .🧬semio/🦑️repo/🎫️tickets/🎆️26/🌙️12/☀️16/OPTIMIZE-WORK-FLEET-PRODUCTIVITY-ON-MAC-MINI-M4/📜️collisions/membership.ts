/** 🔎️ Prints the membership findings of the named workspaces; writes nothing. */
import { resolve } from "node:path";
import { cargoMembershipFindingsV1, discoverCargoWorkspaces } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts";

const root = resolve(process.argv[2] ?? process.cwd());
const owners = discoverCargoWorkspaces(root);
for (const owner of owners.filter((row) => ["Cargo.toml", "🧰️framework/Cargo.toml", "✏️s/Cargo.toml"].includes(row.manifest))) {
  console.log(owner.manifest, JSON.stringify(cargoMembershipFindingsV1(root, owners, owner), null, 1));
}
