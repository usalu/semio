import Ajv2020 from "ajv/dist/2020.js";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const root = process.env.SEMIO_PROJECTION_ROOT ?? ".";
const base = resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job");
const schema = JSON.parse(readFileSync(resolve(base, "projection-publication.schema.json"), "utf8"));
const corpus = JSON.parse(readFileSync(resolve(base, "projection-publication.json"), "utf8"));
const validate = new Ajv2020({ allErrors: true }).compile(schema);
if (!validate(corpus)) throw new Error(JSON.stringify(validate.errors));
for (const row of corpus.cases) {
  const called = row.funded && [row.operation, row.session, row.receipt, row.frontier].every((value, index) => value === [17, "owner", "owner", "current"][index]);
  if (called !== row.called || !called !== row.inputRetained) throw new Error(row.name);
}
console.log(`Validated ${corpus.cases.length} publication oracle cases`);
