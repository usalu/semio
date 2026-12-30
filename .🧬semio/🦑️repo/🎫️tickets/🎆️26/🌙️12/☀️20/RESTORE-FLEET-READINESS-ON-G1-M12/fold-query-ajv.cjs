const fs = require('fs');
const Ajv = require('ajv');
const schema = JSON.parse(fs.readFileSync(process.argv[2], 'utf8'));
const cases = JSON.parse(fs.readFileSync(process.argv[3], 'utf8')).cases;
const results = JSON.parse(fs.readFileSync(process.argv[4], 'utf8'));
const validate = new Ajv({allErrors: true}).compile({$schema: schema.$schema, definitions: schema.definitions, $ref: '#/definitions/Reply'});
const validateRequest = new Ajv({allErrors: true}).compile({$schema: schema.$schema, definitions: schema.definitions, $ref: '#/definitions/Request'});
if (results.length !== cases.length) throw Error('case count');
for (let index = 0; index < results.length; index++) {
  if (!validate(results[index])) throw Error(JSON.stringify(validate.errors));
  if (validateRequest(cases[index].request) === (cases[index].reason === 'request')) throw Error('request: ' + cases[index].name);
  if (results[index].decision !== cases[index].decision || results[index].reason !== cases[index].reason || results[index].mayPublish !== false) throw Error(cases[index].name);
}
process.stdout.write('AJV draft reply validation passed\n');
