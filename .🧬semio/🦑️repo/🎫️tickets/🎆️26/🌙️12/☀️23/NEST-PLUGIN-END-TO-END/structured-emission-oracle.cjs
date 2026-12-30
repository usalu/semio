const fs = require('node:fs');
const assert = require('node:assert/strict');
const Ajv = require('ajv');
const path = require('node:path');
const read = name => JSON.parse(fs.readFileSync(path.join(__dirname, name), 'utf8'));
const ajv = new Ajv();
const data = read('structured-emission-cases.json');
assert(ajv.validate(read('structured-emission-cases.schema.json'), data), ajv.errorsText());
for (const test of data.cases) {
  const validate = ajv.compile({type:'object', required:['topic','payload'], properties:{topic:{const:test.topic},payload:{type:'object',required:test.required,properties:{appId:{const:test.appId},...Object.fromEntries(test.required.filter(x=>x!=='appId').map(x=>[x,x==='label'?{anyOf:[{type:'string'},{type:'object',minProperties:1,maxProperties:16,propertyNames:{minLength:1,maxLength:35},additionalProperties:{type:'string'}}]}:{type:'string'}]))}}}});
  const excluded = new Set(test.excluded ?? []), seen = new Set(), selected = [], encoded = [];
  let bytes = 2, outcome = 'ok';
  for (const [index,entry] of test.entries.entries()) {
    if (excluded.size + selected.length >= (test.maximumModules ?? Infinity)) break;
    if (!validate(entry.topicContribution)) continue;
    const id = entry.topicContribution.payload.moduleId;
    if (test.deduplicate && (excluded.has(id) || seen.has(id))) continue;
    const text = JSON.stringify([{pluginId:entry.pluginId,topicContribution:{topic:entry.topicContribution.topic,payload:entry.topicContribution.payload}}]);
    const additional = Buffer.byteLength(text) - 2 + Number(selected.length !== 0);
    if (bytes + additional > (test.outputLimit ?? Infinity)) {
      if (test.requireCompleteOutput) { outcome = 'limit'; break; }
      continue;
    }
    selected.push(index); encoded.push(text); seen.add(id); bytes += additional;
  }
  assert.equal(outcome,test.outcome ?? 'ok',test.name + ' outcome');
  assert.deepEqual(selected,test.selected,test.name);
  assert.deepEqual(encoded,test.encoded,test.name + ' encoding');
}
process.stdout.write(`validated ${data.cases.length} projection cases with Ajv\n`);
