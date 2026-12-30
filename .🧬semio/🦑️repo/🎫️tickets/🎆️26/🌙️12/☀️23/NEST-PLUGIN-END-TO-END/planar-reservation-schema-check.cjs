const fs = require('node:fs');
const { createRequire } = require('node:module');
const requireRoot = createRequire(process.cwd() + '/package.json');
const Ajv = requireRoot('ajv');
const path = '✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧷️change-copy-states/🧬️schema/🔣️.json';
const schema = JSON.parse(fs.readFileSync(path, 'utf8'));
const validate = new Ajv({ strict: false }).compile(schema);
const placement = { partId: 'beam', copy: 0, stockId: 'board', stockCopy: 0, pose: { x: 0, y: 0, angle: 0, mirrored: false }, pinned: true };
const key = { partId: 'beam', copy: 0 };
for (const state of [{kind:'waiting'}, {kind:'reserved'}, {kind:'placed', placement}]) {
  const op = { changes: [{ key, expected: {kind:'waiting'}, replacement: state }] };
  if (!validate(op)) throw new Error(JSON.stringify(validate.errors));
}
for (const state of [{kind:'reserved', placement}, {kind:'placed'}, {kind:'waiting', surprise:true}, {kind:'unknown'}]) {
  if (validate({changes:[{key, expected:{kind:'waiting'}, replacement:state}]})) throw new Error('accepted invalid state');
}
console.log('AJV: guarded copy-state schema passed 3 valid and 4 invalid cases');

const base = '✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any';
for (const name of ['🧬️schema/📸️snapshot/🔣️.json', '🧬️schema/🔺️diff/🔣️.json', '🧬️schema/🧬️mutations/🔣️.json', '🧬️schema/🧬️mutations/🔁️replace-content/🧬️schema/🔣️.json']) {
  const data = JSON.parse(fs.readFileSync(base + '/' + name, 'utf8'));
  new Ajv({ strict: false }).compile(data);
}
const ts = requireRoot('typescript');
for (const name of ['🧬️schema/📸️snapshot/🟦️.ts','🧬️schema/🔺️diff/🟦️.ts','🧬️schema/🧬️mutations/🟦️.ts']) {
  const file = ts.createSourceFile(name, fs.readFileSync(base + '/' + name, 'utf8'), ts.ScriptTarget.Latest, true);
  if (file.parseDiagnostics.length) throw new Error(name + ': ' + JSON.stringify(file.parseDiagnostics));
}
const graphql = requireRoot('graphql');
for (const name of ['🧬️schema/📸️snapshot/🔗️.graphql','🧬️schema/🔺️diff/🔗️.graphql','🧬️schema/🧬️mutations/🔗️.graphql']) graphql.parse(fs.readFileSync(base + '/' + name, 'utf8'));
console.log('AJV, TypeScript parser and GraphQL parser accepted planar declarations');

const protobuf = requireRoot('protobufjs');
for (const name of ['🧬️schema/📸️snapshot/🛰️.proto','🧬️schema/🔺️diff/🛰️.proto','🧬️schema/🧬️mutations/🛰️.proto']) protobuf.parse(fs.readFileSync(base + '/' + name, 'utf8'));
console.log('protobufjs parsed all planar schema declarations');

const snapshotSchema = JSON.parse(fs.readFileSync(base + '/🧬️schema/📸️snapshot/🔣️.json', 'utf8'));
const snapshotValid = new Ajv({ strict: false }).compile(snapshotSchema);
const scene = JSON.parse(fs.readFileSync(base + '/🖼️scene/🧪️tests/🧫️fixtures/🔣️.json', 'utf8')).document;
scene.waitingReservations = [{ partId: 'a', copy: 2 }];
if (!snapshotValid(scene)) throw new Error(JSON.stringify(snapshotValid.errors));
console.log('AJV accepted a planar snapshot containing a reservation');
