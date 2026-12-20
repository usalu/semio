import Ajv from "ajv";
import { readFileSync } from "node:fs";
const path = "✏️s/🔌️plugins/🀄️wfc/⚙️engine/🧿️oracle/🧫️semantic-step/🔣️.json";
const value = JSON.parse(readFileSync(path, "utf8"));
const schema = { type: "object", required: ["name", "start", "expected", "cases"], properties: { name: { const: "visible-turn-semantic-step" }, start: { const: 0 }, expected: { const: 1 }, cases: { type: "array", minItems: 4, items: { type: "object", required: ["id", "start", "decided", "limit", "turns", "expected"], properties: { id: { type: "string" }, start: { type: "integer", minimum: 0 }, decided: { type: "integer", minimum: 0 }, limit: { type: ["integer", "null"] }, turns: { type: "array", items: { type: "object", required: ["visible", "delta"], properties: { visible: { type: "boolean" }, delta: { type: "integer" } } } }, expected: { type: "object", required: ["work", "decided", "consumed"] } } } } } };
const check = new Ajv().compile(schema);
if (!check(value)) throw Error(JSON.stringify(check.errors));
for (const row of value.cases) {
  let work = row.start, decided = row.decided, fresh = 0, consumed = 0;
  for (const turn of row.turns) {
    consumed++; decided += turn.delta;
    if (turn.visible) { work++; fresh++; }
    if (fresh >= 48 || (fresh > 0 && row.limit !== null && work >= row.limit)) break;
  }
  const result = { work, decided, consumed };
  if (JSON.stringify(result) !== JSON.stringify(row.expected)) throw Error(row.id + JSON.stringify(result));
  console.log(row.id, JSON.stringify(result));
}
