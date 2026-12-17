import Ajv2020 from "ajv/dist/2020.js";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const root = process.env.SEMIO_PROJECTION_ROOT ?? ".";
const base = resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job");
const schema = JSON.parse(readFileSync(resolve(base, "projection-route.schema.json"), "utf8"));
const corpus = JSON.parse(readFileSync(resolve(base, "projection-route.json"), "utf8"));
const validate = new Ajv2020({ allErrors: true }).compile(schema);
for (const row of corpus.cases) {
  if (validate(row.route) !== row.accepted) throw new Error(row.name);
}
console.log(`Validated ${corpus.cases.length} reserved projection route cases`);
