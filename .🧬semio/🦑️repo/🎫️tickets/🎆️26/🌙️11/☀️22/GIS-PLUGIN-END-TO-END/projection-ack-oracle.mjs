import Ajv2020 from "ajv/dist/2020.js";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const base = resolve(process.env.SEMIO_PROJECTION_ROOT ?? ".", "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job");
const schema = JSON.parse(readFileSync(resolve(base, "projection-ack.schema.json"), "utf8"));
const corpus = JSON.parse(readFileSync(resolve(base, "projection-ack.json"), "utf8"));
const validate = new Ajv2020({ allErrors: true }).compile(schema);
if (!validate(corpus)) throw new Error(JSON.stringify(validate.errors));
for (const row of corpus.cases) {
  const ready = [row.output && "output", row.worker && "worker"].filter(Boolean);
  const selected = ready.length === 2 ? ready[Number(row.workerTurn)] : ready[0] ?? "authority";
  if (selected !== row.expected) throw new Error(row.name);
}
console.log(`Validated ${corpus.cases.length} acknowledgement interleavings`);
