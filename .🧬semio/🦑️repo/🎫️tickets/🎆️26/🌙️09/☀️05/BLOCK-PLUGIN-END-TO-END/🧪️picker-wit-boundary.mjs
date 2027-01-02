import { readFileSync } from "node:fs";
import Ajv from "ajv";
const root = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/BLOCK-PLUGIN-END-TO-END/";
const schema = JSON.parse(readFileSync(root + "picker-published.schema.json", "utf8"));
const validate = new Ajv().compile(schema);
const cases = JSON.parse(readFileSync(root + "picker-wit-boundary.json", "utf8"));
for (const row of cases) {
 const projected = { operation:"18446744073709551615", generation:"0", revision:Buffer.from(row.revision).toString("hex"), replacement:row.replacement };
 const accepted = row.phase === "complete" && row.result === "accepted" && !!validate(projected);
 if (accepted !== row.accepted) throw new Error(row.name);
}
console.log(`Ajv + Buffer validated ${cases.length} WIT boundary vectors`);
