import Ajv2020 from "ajv/dist/2020.js";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const base = resolve(process.env.SEMIO_PROJECTION_ROOT ?? ".", "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job");
const schema = JSON.parse(readFileSync(resolve(base, "projection-continuation.schema.json"), "utf8"));
const corpus = JSON.parse(readFileSync(resolve(base, "projection-continuation.json"), "utf8"));
const validate = new Ajv2020({ allErrors: true }).compile(schema);
if (!validate(corpus)) throw new Error(JSON.stringify(validate.errors));
for (const row of corpus.cases) {
  const same = row.started && ["source", "request", "receipt"].every(key => row[key] === row["next" + key[0].toUpperCase() + key.slice(1)]);
  if (same !== row.expected) throw new Error(row.name);
}
console.log(`Validated ${corpus.cases.length} continuation identity cases`);
