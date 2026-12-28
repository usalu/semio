const Ajv = require("ajv");
const fs = require("node:fs");
const assert = require("node:assert/strict");
const [schema, fixtures] = ["🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🧬️schema/🖼️presentation/🔣️.json", "🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🧪️tests/🧫️fixtures/🖼️presentation/🔣️.json"].map(file => JSON.parse(fs.readFileSync(file, "utf8")));
const validate = new Ajv({useDefaults:true,strict:false}).compile({$defs:schema.$defs,$ref:"#/$defs/IoPortSpec"});
for (const source of [...fixtures.ports,{id:"empty",label:"Empty",cardinality:""}]) {
  const port = structuredClone(source);
  assert.ok(validate(port), JSON.stringify(validate.errors));
  assert.equal(port.cardinality, source.cardinality ?? "!");
  assert.equal(port.visible, source.visible ?? true);
  assert.equal(port.shape, source.shape ?? "semicircle");
  console.log(port.id, JSON.stringify(port.cardinality), port.visible, port.shape);
}
