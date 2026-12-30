import { readFile } from 'node:fs/promises';
import assert from 'node:assert/strict';
import Ajv2020 from '../../../../../../../node_modules/ajv/dist/2020.js';
const cases = JSON.parse(await readFile('✏️s/🔌️plugins/📑️tender/🧪️tests/native-layout-stories.json', 'utf8'));
const ajv = new Ajv2020({strict: false});
const validate = ajv.compile({type:'array',items:{type:'object',required:['id','content','styleRuns'],properties:{id:{type:'string'},content:{type:'string'},styleRuns:{type:'array'}}}});
for (const row of cases) {
  const valid = validate(row.stories) && new Set(row.stories.map(story => story.id)).size === row.stories.length;
  assert.equal(valid, row.valid, JSON.stringify(row));
}
console.log(`Ajv independently validated ${cases.length} Tender story vectors`);
