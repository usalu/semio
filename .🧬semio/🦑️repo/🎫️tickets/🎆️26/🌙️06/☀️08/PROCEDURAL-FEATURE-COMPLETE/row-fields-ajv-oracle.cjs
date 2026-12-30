const assert = require("node:assert/strict");
const Ajv = require("ajv");
const fixture = require("../../../../../../../🧰️framework/🔨️modules/🛠️tool-machine/🕸️node-graph-edit/row-fields.json");
const ajv = new Ajv({ allErrors: true });
for (const law of fixture.cases) {
  const properties = Object.fromEntries(law.fields.map(field => [field, {}]));
  properties.operation = { const: law.operation };
  if (law.operation === "duplicate") properties.nodeIds = { type: "array", minItems: 1, uniqueItems: true, items: { type: "string", minLength: 1 } };
  const validate = ajv.compile({ type: "object", properties, required: law.fields, additionalProperties: false });
  assert.equal(validate(law.sample), true, law.operation);
  for (const field of law.fields) {
    const row = { ...law.sample }; delete row[field];
    assert.equal(validate(row), false, law.operation + " missing " + field);
  }
  assert.equal(validate({ ...law.sample, unexpected: 1 }), false, law.operation + " extra");
  if (law.operation === "duplicate") {
    for (const nodeIds of [[], [""], ["a", "a"], [1]]) assert.equal(validate({ ...law.sample, nodeIds }), false);
    assert.equal(validate({ ...law.sample, nodeIds: ["β", "a"] }), true);
  }
}
const rules = {
  Id: {type:"string", minLength:1}, Text: {type:"string"}, Finite: {type:"number"},
  Scalar: {anyOf:[{type:"null"},{type:"boolean"},{type:"string"},{type:"number"}]},
  U32: {type:"integer", minimum:0, maximum:4294967295},
  Side: {enum:["input","output"]}, Direction: {enum:["input","output"]},
  Ids0: {type:"array", minItems:0}, Ids1: {type:"array", minItems:1}, Ids2: {type:"array", minItems:2},
};
for (const law of fixture.scalarCases) {
  const shape = fixture.cases.find(row => row.operation === law.operation);
  const position = shape.fields.indexOf(law.field), rule = shape.roles[position];
  assert.ok(position >= 0);
  assert.equal(ajv.compile(rules[rule])(law.value), law.accepted, law.operation + "." + law.field);
}
const validateDuplicate = ajv.compile(fixture.duplicateContract);
for (const law of fixture.duplicateCases) assert.equal(validateDuplicate(law.row), law.accepted);
for (const law of fixture.idListCases) {
  const validate = ajv.compile({ type: "array", minItems: law.minimum, uniqueItems: true, items: { type: "string", minLength: 1 } });
  const before = JSON.stringify(law.ids);
  assert.equal(validate(law.ids), law.accepted, JSON.stringify(law));
  assert.equal(JSON.stringify(law.ids), before);
}
const cancel = fixture.idListCancel;
assert.equal(ajv.compile({ type: "array", minItems: cancel.minimum, uniqueItems: true, items: { type: "string", minLength: 1 } })(cancel.ids), true);
assert.ok(cancel.steps > 0 && cancel.ids.length > 1);
console.log("AJV closed-row and ID-list contracts passed", fixture.cases.length, fixture.duplicateCases.length, fixture.idListCases.length);
