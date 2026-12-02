/** 🎚️ Checks Draw export source Work funding against the portable fixture and SQLite. */
import Ajv from "ajv";
import { Database } from "bun:sqlite";
import { join } from "node:path";

const root = Bun.argv.at(-1)!;
const fixture = join(root, "🧪️tests/🧫️fixtures/📦️transport");
const law = await Bun.file(join(fixture, "⏱️work.json")).json() as {
  unitsPerStep: number;
  stepMicros: number;
  cases: { hostUnits: number; fundedUnits: number }[];
};
const schema = await Bun.file(join(fixture, "📐️work.json")).json();
const validate = new Ajv({ strict: true }).compile(schema);
if (!validate(law)) throw Error(JSON.stringify(validate.errors));

const source = await Bun.file(join(root, "🧵️export/🦀️.rs")).text();
const definition = /ToolExecutionContract::resumable\(4_096,\s*4_096,\s*([\d_]+),\s*OUTPUT_LIMIT,\s*([\d_]+)/.exec(source);
if (!definition) throw Error("Missing export contract");
const units = Number(definition[1]!.replaceAll("_", ""));
const micros = Number(definition[2]!.replaceAll("_", ""));

const db = new Database(":memory:", { strict: true });
const clamp = db.query<{ funded: number }, { host: number; limit: number }>("SELECT min($host, $limit) AS funded");
const output = law.cases.map(row => clamp.get({ host: row.hostUnits, limit: units })!.funded);
const expected = law.cases.map(row => row.fundedUnits);
console.log(JSON.stringify({ units, micros, output, expected }));
if (units !== law.unitsPerStep || micros !== law.stepMicros || output.some((n, i) => n !== expected[i])) process.exitCode = 1;
