import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { join } from "node:path";

const root = "🌎️hub/🧩️compositions/📕️norm";
const composition = await Bun.file(join(root, "🧩️composition/🔣️.json")).json() as {
  owners: { id: string; root: string; families: string[] }[];
};
const component = "🧩️component/📦️packages/🦀️rust/Cargo.toml";
type Variant = { variant: string; app: string; ports: { react: number; wgpu: number } };
type Cargo = { package: { metadata: { component: { package: string }; semio: { playground?: Variant[] } } } };
const sources = ["", ...composition.owners.map(owner => owner.root)];
const manifests = await Promise.all(sources.map(async rootPart =>
  Bun.TOML.parse(await Bun.file(join(root, rootPart, component)).text()) as Cargo));
const recipes = manifests.flatMap(({ package: { metadata } }) =>
  (metadata.semio.playground ?? []).map(recipe => ({ ...recipe, owner: metadata.component.package.replace(/^semio:/u, "") })));
const expected = composition.owners.flatMap(owner => owner.families.map(variant =>
  ({ variant, owner: owner.id, app: "s." + owner.id + "." + variant + "@1/*#editor" })));

using db = new Database(":memory:");
const view = db.query(`SELECT json_extract(value, '$.variant') AS variant, json_extract(value, '$.owner') AS owner,
  json_extract(value, '$.app') AS app FROM json_each(?1) ORDER BY variant, owner`);
assert.deepEqual(view.all(JSON.stringify(recipes)), view.all(JSON.stringify(expected)), "each declared family has one playground owned by its composition");
const collisions = db.query(`SELECT json_extract(value, '$.ports.react') AS port FROM json_each(?1)
  UNION ALL SELECT json_extract(value, '$.ports.wgpu') FROM json_each(?1)`).all(JSON.stringify(recipes));
assert.equal(new Set(collisions.map(row => (row as { port: number }).port)).size, recipes.length * 2, "each engine has a unique port");
console.log("Verified " + expected.length + " authored Norm playground owner and application pairs and their distinct engine ports");
