import { readFileSync, writeFileSync } from 'node:fs';
const file = '✏️s/🔌️plugins/🏭️process/🧩️extensions/🪵️wood/🧩️component/🔣️.json';
const original = readFileSync(file, 'utf8');
let source = original;
const object = JSON.parse(source);
for (const entry of [object.manifest.topicContributions[0].payload, object.contributions.topicContributions[0].payload]) {
  const machines = JSON.parse(entry.machinesJson);
  const machine = Array.isArray(machines) ? machines.find(item => item.id === 'cncRouter') : machines.machines?.find(item => item.id === 'cncRouter');
  const capability = machine?.capabilities.find(item => item.id === 'pocket');
  if (!['pocketCut', 'routedPass'].includes(capability?.recipe?.recipe) || capability.recipe.diameter !== 'endmillDiameter' || capability.recipe.depth !== 'pocketDepth') throw Error('unexpected router catalog');
}
const replacements = [
  ['"recipe":"pocketCut","diameter":"endmillDiameter","depth":"pocketDepth"', '"recipe":"routedPass","diameter":"endmillDiameter","depth":"pocketDepth"'],
  ['"label":{"en":"Pocket","de":"Tasche"},"description":{"en":"Clears a round pocket with an end mill.","de":"Fräst eine runde Tasche mit einem Schaftfräser aus."}', '"label":{"en":"Routed Pass","de":"Fräsbahn"},"description":{"en":"Routes an authored path with an end mill.","de":"Fräst eine vorgegebene Bahn mit einem Schaftfräser."}'],
];
for (const [before, after] of replacements) {
  const encoded = text => JSON.stringify(text).slice(1, -1);
  const old = encoded(before), replacement = encoded(after);
  if (!source.includes(old) && source.split(replacement).length === 3) continue;
  if (source.split(old).length !== 3) throw Error('expected two exact router catalog copies');
  source = source.replaceAll(old, replacement);
}
const updated = JSON.parse(source);
const before = object.manifest.topicContributions[0].payload.machinesJson;
const after = updated.manifest.topicContributions[0].payload.machinesJson;
if (object.contributions.topicContributions[0].payload.machinesJson !== before || updated.contributions.topicContributions[0].payload.machinesJson !== after) throw Error('catalog copies differ');
const binaryFile = '✏️s/🔌️plugins/🏭️process/🧩️extensions/🪵️wood/🧩️component/🛂️.descriptor.semio';
const binary = readFileSync(binaryFile);
const codec = await import(new URL('🧰️framework/🔨️modules/🎁️packs/🟦️.ts', 'file://' + process.cwd() + '/').href);
const decoded = codec.decodePackValue(binary);
if (!Buffer.from(codec.encodePackValue(decoded)).equals(binary)) throw Error('descriptor codec is not byte-exact');
if (decoded.manifest.topicContributions[0].payload.machinesJson !== before || decoded.contributions.topicContributions[0].payload.machinesJson !== before) throw Error('binary catalog differs from JSON');
decoded.manifest.topicContributions[0].payload.machinesJson = after;
decoded.contributions.topicContributions[0].payload.machinesJson = after;
const rewritten = Buffer.from(codec.encodePackValue(decoded));
const check = codec.decodePackValue(rewritten);
if (check.manifest.topicContributions[0].payload.machinesJson !== after || check.contributions.topicContributions[0].payload.machinesJson !== after) throw Error('descriptor round trip failed');
if (process.argv.includes('--write') && source !== original) {
  if (readFileSync(file, 'utf8') !== original || !readFileSync(binaryFile).equals(binary)) throw Error('catalog changed while validating');
  writeFileSync(file, source);
  if (!readFileSync(binaryFile).equals(binary)) throw Error('binary catalog changed while validating');
  writeFileSync(binaryFile, rewritten);
}
console.log(`${source === original ? 'Verified live' : 'Validated prospective'} routed catalog and canonical binary projection`);
