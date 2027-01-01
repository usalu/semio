const fs = require("fs");
const Ajv = require("ajv");
const root = "✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🧠️precompute/🧪️tests/";
const schema = JSON.parse(fs.readFileSync(root + "door-thermal.schema.json"));
const cases = JSON.parse(fs.readFileSync(root + "door-thermal.fixture.json"));
const validate = new Ajv().compile(schema);
if (!validate(cases)) throw Error(JSON.stringify(validate.errors));
for (const row of cases) {
  const expected = row.doors.length ? {rule: "doorThermalUnsupported", entity: row.doors[0]} : null;
  if (JSON.stringify(expected) !== JSON.stringify(row.refusal)) throw Error("door admission mismatch");
}
console.log(`validated ${cases.length} door thermal admission cases`);
