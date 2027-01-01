const fs = require('node:fs');
const { createRequire } = require('node:module');
const Ajv = createRequire(process.cwd() + '/package.json')('ajv');
const read = path => JSON.parse(fs.readFileSync(path, 'utf8'));
const root = '✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any';
const tool = root + '/✏️editor/🎭️modes/✏️edit/🛠️tools/🪺️nest';
const ajv = new Ajv({ strict: false });
ajv.addSchema(read(root + '/🧬️schema/📸️snapshot/🔣️.json'));
const validate = ajv.compile(read(tool + '/🧬️schema/🔣️.json'));
const { base, valid, invalid } = read(tool + '/🧪️tests/🧫️fixtures/run-view-contract.json');
for (const patch of [{}, ...valid]) {
  if (!validate({ ...base, ...patch })) throw new Error(JSON.stringify(validate.errors));
}
for (const patch of invalid) {
  if (validate({ ...base, ...patch })) throw new Error('accepted invalid tick ' + JSON.stringify(patch));
}
console.log(`Planar tick contract accepted ${1+valid.length} valid frames and rejected ${invalid.length} malformed payloads.`);
