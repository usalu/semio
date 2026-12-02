const fs = require('node:fs');
const path = require('node:path');
const Ajv = require(path.join(process.cwd(), 'node_modules/ajv'));

const fixturePath = '✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎥️set-camera/🧪️tests/🔬️unit/🧫️host-view.json';
const fixture = JSON.parse(fs.readFileSync(fixturePath, 'utf8'));
const ajv = new Ajv({ allErrors: true });
const validateFixture = ajv.compile({
  type: 'object', additionalProperties: false,
  required: ['windowId', 'activeUtilityByWindowId', 'poseX', 'expectedWindowMutations', 'wrongKindFault'],
  properties: {
    windowId: { const: 'window' },
    activeUtilityByWindowId: {
      type: 'object', minProperties: 7, maxProperties: 7, additionalProperties: false,
      required: ['window', 'world', 'section', 'schedule', 'family', 'family-view', 'sheet'],
      properties: { window: { const: 'inspect' }, world: { type: 'null' }, section: { type: 'null' }, schedule: { type: 'null' }, family: { type: 'null' }, 'family-view': { type: 'null' }, sheet: { type: 'null' } },
    },
    poseX: { type: 'number' }, expectedWindowMutations: { const: 1 }, wrongKindFault: { const: 'bim.camera.pose-mismatch' },
  },
});
if (!validateFixture(fixture)) throw new Error(ajv.errorsText(validateFixture.errors));
const validPlanPose = ajv.compile({
  type: 'object', additionalProperties: false, required: ['address', 'kind', 'pose'],
  properties: { address: { const: fixture.windowId }, kind: { const: 'plan' }, pose: { type: 'object', additionalProperties: false, required: ['dimension', 'x'], properties: { dimension: { const: 2 }, x: { type: 'number' } } } },
});
const cases = [
  { address: fixture.windowId, kind: 'plan', pose: { dimension: 2, x: fixture.poseX } },
  { address: fixture.windowId, kind: 'plan', pose: { dimension: 3, x: fixture.poseX } },
];
const outputs = cases.map(input => validPlanPose(input) ? { mutations: 1 } : { fault: 'bim.camera.pose-mismatch' });
if (outputs[0].mutations !== fixture.expectedWindowMutations || outputs[1].fault !== fixture.wrongKindFault) throw new Error('camera fixture mismatch');
process.stdout.write(JSON.stringify({ library: 'Ajv ' + require(path.join(process.cwd(), 'node_modules/ajv/package.json')).version, roster: Object.keys(fixture.activeUtilityByWindowId).length, addressedPlan: fixture.windowId, outputs }) + '\n');
