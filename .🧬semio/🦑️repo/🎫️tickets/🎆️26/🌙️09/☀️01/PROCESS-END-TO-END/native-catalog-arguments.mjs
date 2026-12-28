import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import Ajv from 'ajv';

const fixture = JSON.parse(readFileSync(process.argv[2], 'utf8'));
const ajv = new Ajv({ allErrors: true });
const builtInFields = {
  json: { type: 'string', minLength: 1 },
  unit: { const: 0 },
  unitCount: { const: 1 },
  page: { const: 0 },
  pageCount: { const: 1 },
};
const payload = JSON.stringify([{ pluginId: fixture.receiver, topicContribution: { topic: 'test.own', payload: {} } }]);
for (const { args, indices } of fixture.transport) {
  const properties = Object.fromEntries(args.filter((key) => Object.hasOwn(builtInFields, key)).map((key) => [key, builtInFields[key]]));
  const validate = ajv.compile({
    type: 'object',
    properties,
    required: [...new Set(['json', ...Object.keys(properties)])],
    additionalProperties: false,
  });
  assert.equal(validate({ json: payload, ...indices }), indices !== null, JSON.stringify(validate.errors));
  if (indices !== null) {
    for (const key of Object.keys(builtInFields).filter((key) => !args.includes(key))) {
      assert.equal(validate({ json: payload, ...indices, [key]: 0 }), false, key);
    }
    assert.equal(JSON.parse(payload)[0].pluginId, fixture.receiver);
  }
}
console.log(`${fixture.transport.length} native contribution argument contracts verified with Ajv`);
