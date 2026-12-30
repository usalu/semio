import { readFileSync } from "node:fs";
import Ajv from "ajv";
import { csvParseRows, csvFormatRows } from "d3-dsv";

const read = (name: string) => JSON.parse(readFileSync(new URL(name, import.meta.url), "utf8"));
const schema = read("csv-txt.schema.json"), fixture = read("csv-txt.cases.json");
const validate = new Ajv({ strict: true, allErrors: true }).compile(schema);
if (!validate(fixture)) throw new Error(JSON.stringify(validate.errors));
for (const row of fixture.cases) {
  const parsed = row.input === "" ? [] : csvParseRows(row.input);
  const printed = row.rows.length ? `${csvFormatRows(row.rows)}\n` : "";
  if (JSON.stringify(parsed) !== JSON.stringify(row.rows) || printed !== row.canonical)
    throw new Error(`Independent d3-dsv disagrees: ${row.id}`);
}
if (validate({ ...fixture, unexpected: true })) throw new Error("Schema accepted an extra field");
console.log(`Ajv and d3-dsv accepted ${fixture.cases.length} independent CSV examples`);
