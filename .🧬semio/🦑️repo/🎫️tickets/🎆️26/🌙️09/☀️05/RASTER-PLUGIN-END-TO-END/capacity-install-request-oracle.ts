import Ajv from 'ajv';
import { readFileSync } from 'node:fs';
const schema = JSON.parse(readFileSync('🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json', 'utf8'));
const fixture = JSON.parse(readFileSync(new URL('./capacity-install-request.json', import.meta.url), 'utf8'));
const validate = new Ajv({ strict: false }).compile({ ...schema, $ref: '#/definitions/Request' });
let failures = 0;
for (const { name, expected, ...fields } of fixture.cases) {
  const actual = validate({ ...fixture.request, ...fields });
  console.log(name + ': ' + actual + ' expected ' + expected);
  if (actual !== expected) failures++;
}
if (failures) process.exitCode = 1;
