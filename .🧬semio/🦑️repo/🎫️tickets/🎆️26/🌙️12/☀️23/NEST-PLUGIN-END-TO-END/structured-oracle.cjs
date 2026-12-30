const fs = require('fs');
const Ajv = require('ajv');
const assert = require('assert');
const f = JSON.parse(fs.readFileSync(__dirname + '/structured-oracle.json', 'utf8'));
const ajv = new Ajv();
const valid = ajv.compile({type:'object', required:['pluginId'], properties:{pluginId:{type:'string'},topicContribution:{anyOf:[{type:'null'},{type:'object',required:['topic','payload'],properties:{topic:{type:'string'}}}]}}});
assert(f.entries.every(valid));
assert(!valid(f.invalid));
const p = f.policy, seen = new Set(p.excluded), result = [];
for (const e of f.entries) {
  if (p.excluded.length + result.length >= p.maximumModules) break;
  const t = e.topicContribution, v = t && t.payload;
  if (!v || typeof v !== 'object' || Array.isArray(v) || t.topic !== p.topic || v.appId !== p.appId || !p.fields.every(k => typeof v[k] === 'string') || seen.has(v.moduleId)) continue;
  seen.add(v.moduleId); result.push(e);
}
assert.deepStrictEqual(result.map(e => e.pluginId), f.selected);
const encoded = JSON.stringify(result);
assert.deepStrictEqual(JSON.parse(encoded), result);
assert(encoded.includes('Holz \\\"A\\\"'));
assert.strictEqual(Buffer.byteLength('[]'), f.outputLimits.exact);
assert(Buffer.byteLength('[]') > f.outputLimits.below);
console.log('Ajv and JSON oracle agree');
