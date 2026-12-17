import Ajv2020 from "ajv/dist/2020.js";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const root = process.env.SEMIO_PROJECTION_ROOT ?? ".";
const base = resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job");
const schema = JSON.parse(readFileSync(resolve(base, "projection-handoff.schema.json"), "utf8"));
const corpus = JSON.parse(readFileSync(resolve(base, "projection-handoff.json"), "utf8"));
const validate = new Ajv2020({ allErrors: true }).compile(schema);
if (!validate(corpus)) throw new Error(JSON.stringify(validate.errors));
for (const row of corpus.cases) {
  const transfer = row.sameWorker && row.sameSource && row.funded && !row.cancelled;
  if (transfer !== row.transfer || transfer !== row.acknowledge) throw new Error(row.name);
}
console.log(`Validated ${corpus.cases.length} handoff custody cases`);
