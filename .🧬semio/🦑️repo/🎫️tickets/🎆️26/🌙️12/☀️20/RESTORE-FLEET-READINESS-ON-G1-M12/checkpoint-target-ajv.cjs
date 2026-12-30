const fs = require('fs');
const Ajv = require('ajv');
const expected = JSON.parse(fs.readFileSync(process.argv[2], 'utf8'));
const actual = JSON.parse(fs.readFileSync(process.argv[3], 'utf8'));
const entry = value => ({type: 'object', required: Object.keys(value), properties: Object.fromEntries(Object.entries(value).map(([key, item]) => [key, {const: item}]))});
const schema = {type: 'object', required: ['generation', 'cursors', 'files', 'queue'], properties: {generation: {const: expected.generation}, cursors: {const: expected.cursors}, files: entry(expected.files), queue: entry(expected.queue)}};
const validate = new Ajv({allErrors: true}).compile(schema);
if (!validate(actual)) throw new Error(JSON.stringify(validate.errors));
process.stdout.write('AJV checkpoint fixture passed\n');
