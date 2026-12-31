/** Every habitat and season file, the climate and the world file against their JSON schemas with ajv. */
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";

const root = "/Users/ueli/Documents/semio";
const S = join(root, "🎓️teaching/🏛️architecture/🧍️staffage");
const Ajv = createRequire(join(root, "package.json"))("ajv").default;
const read = (p) => JSON.parse(readFileSync(p, "utf8"));
const vegetation = join(S, "🗂️catalog/🌳️vegetation");
const per = (part) => readdirSync(vegetation).map((a) => join(vegetation, a, part, "🔣️.json")).filter(existsSync);
for (const [schema, files] of [
  ["🌱️habitat", per("🌱️habitat")],
  ["🍂️season", per("🍂️season")],
  ["🌍️climate", [join(S, "🗂️catalog/🌍️climate/🔣️.json"), join(S, "🗂️catalog/🗺️world/🔣️.json")]],
]) {
  const ajv = new Ajv({ strict: false });
  for (const shared of ["🧬️schema/🔣️.json", "🧬️schema/🎭️style/🔣️.json"]) ajv.addSchema(read(join(S, shared)));
  const validate = ajv.compile(read(join(S, "🧬️schema", schema, "🔣️.json")));
  const invalid = files.filter((f) => !validate(read(f))).map((f) => f.slice(S.length + 1));
  console.log(schema, files.length, "files,", invalid.length, "invalid", invalid.slice(0, 5));
}
