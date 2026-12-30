import { readFile } from 'node:fs/promises';
import assert from 'node:assert/strict';
import Ajv2020 from '../../../../../../../node_modules/ajv/dist/2020.js';
const file = '✏️s/🔌️plugins/📑️tender/🧪️tests/native-layout-markers.json';
const cases = JSON.parse(await readFile(file, 'utf8'));
const ajv = new Ajv2020({strict: false});
for (const row of cases) {
  const id = `s.tender.layout.${row.kind}`;
  const tagged = {type:'object', required:['questionId'], properties:{questionId:{const:id}}};
  const schema = {type:'array', contains:tagged, minContains:row.required ? 1 : 0, maxContains:row.required ? 1 : 0,
    items:{if:tagged, then:{type:'object', required:['questionId','value'], additionalProperties:false, properties:{questionId:{const:id}, value:{type:'object',required:['kind','value'],additionalProperties:false,properties:{kind:{const:'text'},value:{const:'true'}}}}}}};
  assert.equal(ajv.validate(schema, row.entries), row.valid, JSON.stringify(row));
}
console.log(`Ajv independently validated ${cases.length} Tender marker vectors`);
