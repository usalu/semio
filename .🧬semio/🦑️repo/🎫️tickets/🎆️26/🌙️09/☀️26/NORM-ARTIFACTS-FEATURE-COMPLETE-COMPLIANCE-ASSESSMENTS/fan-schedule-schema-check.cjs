const fs = require('fs');
const Ajv = require('ajv');
const root = '✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema';
const ticket = '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️26/NORM-ARTIFACTS-FEATURE-COMPLETE-COMPLIANCE-ASSESSMENTS';
const read = p => JSON.parse(fs.readFileSync(p, 'utf8'));
const ajv = new Ajv({ strict: false });
ajv.addSchema(read(`${root}/📸️snapshot/🔣️.json`));
const validate = ajv.compile(read(`${root}/🧬️mutations/🌀change-zone-fan-schedule/🧬️schema/🔣️.json`));
for (const vector of read(`${ticket}/fan-schedule-events-vectors.json`)) {
  if (validate(vector.wire) !== vector.valid) throw new Error(JSON.stringify({vector, errors: validate.errors}));
}
console.log('six mutation wire vectors passed');
const diff = read(`${root}/🔺️diff/🔣️.json`);
const validatePatch = ajv.compile({ $defs: diff.$defs, $ref: '#/$defs/Din18599ZonesPatch' });
const patch = Object.fromEntries(diff.$defs.Din18599ZonesPatch.required.map(name => [name, null]));
for (const value of [null, 'individualOffice2018', 'groupOffice2018', 'classroomOrKindergarten2018']) {
  patch.fanSchedule = { value };
  if (!validatePatch(patch)) throw new Error(JSON.stringify(validatePatch.errors));
}
patch.fanSchedule = { value: 'generic' };
if (validatePatch(patch)) throw new Error('editor choice leaked into the diff wire');
console.log('five diff patch vectors passed');
const validateRenewablesPatch = ajv.compile({ $defs: diff.$defs, $ref: '#/$defs/Din18599RenewablesPatch' });
const renewablesPatch = Object.fromEntries(diff.$defs.Din18599RenewablesPatch.required.map(name => [name, null]));
for (const value of [null, { meanPeakPowerKw: 5, performanceFactor: 0.8, planeIrradiationKwhM2: Array(12).fill(100) }]) {
  renewablesPatch.pvMonthly = { value };
  if (!validateRenewablesPatch(renewablesPatch)) throw new Error(JSON.stringify(validateRenewablesPatch.errors));
}
console.log('two PV diff patch vectors passed');
