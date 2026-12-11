const fs = require('fs');
const path = require('path');
const Ajv = require('ajv');
const root = path.resolve(__dirname, '../../../../../../..');
const subset = path.join(root, '✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any');
const read = p => JSON.parse(fs.readFileSync(path.join(subset, p), 'utf8'));
const snapshot = read('🧬️schema/📸️snapshot/🔣️.json');
const payload = read('🧬️schema/🧬️mutations/🖼️set-product-type5-evidence/🧬️schema/🔣️.json');
const diff = read('🧬️schema/🔺️diff/🔣️.json');
const ajv = new Ajv({strict:false});
ajv.addSchema(snapshot);
const validPayload = ajv.compile(payload);
const patchSchema = { $defs:diff.$defs, $ref:'#/$defs/Iso16757ProductsPatch' };
const validPatch = ajv.compile(patchSchema);
const evidence = {geometryId:'geom.filter', recognition:null};
const cases = [
  [validPayload, {productId:'product.pr600', variantId:null, newEvidence:evidence}, true],
  [validPayload, {productId:'product.pr600', variantId:'v1', newEvidence:null}, true],
  [validPayload, {productId:'product.pr600', variantId:null, newEvidence:{geometryId:12, recognition:null}}, false],
  [validPatch, {name:null, type5:{value:evidence}, variantType5:[]}, true],
  [validPatch, {name:null, type5:null, variantType5:[{id:'v1', evidence:{value:null}}]}, true],
  [validPatch, {name:null, type5:null, variantType5:[{id:'v1', evidence:{}}]}, false],
];
for (const [validate, value, expected] of cases) if (validate(value) !== expected) throw new Error(JSON.stringify(validate.errors));
console.log(`${cases.length} mutation and sparse-diff wire cases matched Ajv`);
