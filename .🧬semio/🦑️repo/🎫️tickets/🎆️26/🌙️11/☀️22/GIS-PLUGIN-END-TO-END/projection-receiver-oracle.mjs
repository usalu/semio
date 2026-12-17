import Ajv2020 from "ajv/dist/2020.js";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const root = process.env.SEMIO_PROJECTION_ROOT ?? ".";
const base = resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job");
const schema = JSON.parse(readFileSync(resolve(base, "projection-receiver.schema.json"), "utf8"));
const corpus = JSON.parse(readFileSync(resolve(base, "projection-receiver.json"), "utf8"));
const validate = new Ajv2020({ allErrors: true }).compile(schema);
if (!validate(corpus)) throw new Error(JSON.stringify(validate.errors));
for (const row of corpus.cases) {
  if ((row.source === row.nextSource && row.operation === row.nextOperation) !== row.expected) throw new Error(row.name);
}
console.log(`Validated ${corpus.cases.length} receiver identity cases`);
