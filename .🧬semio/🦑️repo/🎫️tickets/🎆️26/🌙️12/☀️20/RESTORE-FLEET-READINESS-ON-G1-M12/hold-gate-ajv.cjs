const fs = require('fs');
const Ajv = require('ajv');
const cases = JSON.parse(fs.readFileSync(process.argv[2], 'utf8')).cases;
const results = JSON.parse(fs.readFileSync(process.argv[3], 'utf8'));
const schema = {type: 'object', additionalProperties: false, required: ['decision', 'storeUnchanged', 'pendingUnchanged', 'events'], properties: {decision: {const: 'held'}, storeUnchanged: {const: true}, pendingUnchanged: {const: true}, events: {const: 0}}};
const validate = new Ajv({allErrors: true}).compile(schema);
if (results.length !== cases.length) throw Error('case count');
for (let index = 0; index < results.length; index++) {
  if (!validate(results[index]) || results[index].decision !== cases[index].expected) throw Error(cases[index].ingress);
}
process.stdout.write('AJV hold fixture validation passed\n');
