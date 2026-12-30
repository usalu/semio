import { expect, test } from "bun:test";
import Ajv from "ajv";
import { resolve } from "node:path";
import schema from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📣️publication/🧬️schema/🔣️.json" with { type: "json" };
import { publicationIncludesPackageV1 } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📣️publication/🟦️.ts";
import { parseComponentSourceOwnerV1 } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🟦️.ts";
import { PLAYGROUND_BUILD_TARGETS } from "../../../../✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🎮️playgrounds/🟦️.ts";
import declaration from "../🔣️.json" with { type: "json" };
import { normsCatalogPublicationV1, requireNormsCatalogDeclarationV1 } from "../🟦️.ts";

test("Norms catalog authority selects exactly the existing Norms component owners", () => {
  expect(new Ajv({ strict: true }).compile(schema)(declaration)).toBe(true);
  const publication = normsCatalogPublicationV1();
  const rows = PLAYGROUND_BUILD_TARGETS.filter(row => row.pluginId.startsWith("norm-"));
  const owners = [...new Set(rows.map(row => row.cratePath))].sort();
  const roots = publication.contributions.flatMap(row => row.packageRoots).map(root => `${root}/📦️packages/🦀️rust`).sort();
  expect(roots).toEqual(owners);
  expect(new Set(rows.map(row => row.pluginId)).size).toBe(6);
  const workspace = resolve(import.meta.dir, "../../../..");
  for (const row of rows) expect(parseComponentSourceOwnerV1(resolve(workspace, row.cratePath, "Cargo.toml"), workspace).pluginId).toBe(row.pluginId);
  for (const owner of owners) expect(publicationIncludesPackageV1(publication, `${owner}/Cargo.toml`)).toBe(true);
  expect(publicationIncludesPackageV1(publication, "🌎️hub/🧩️compositions/📐️cad/🧩️component/📦️packages/🦀️rust/Cargo.toml")).toBe(false);
});

test("the held cut declares the same catalogue authority as the current Norms runner", () => {
  const narrower = { ...declaration, contributions: declaration.contributions.map(row => ({ ...row, packageRoots: row.packageRoots.slice(1) })) };
  expect(new Ajv({ strict: true }).compile(schema)(narrower)).toBe(true);
  expect(requireNormsCatalogDeclarationV1(declaration)).toEqual(normsCatalogPublicationV1());
  expect(() => requireNormsCatalogDeclarationV1(narrower)).toThrow("different Norms catalog declaration");
});
