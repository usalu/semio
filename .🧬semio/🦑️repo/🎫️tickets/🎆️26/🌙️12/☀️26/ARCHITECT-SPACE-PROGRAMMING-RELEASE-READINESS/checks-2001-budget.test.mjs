import { readFile } from 'node:fs/promises';
import assert from 'node:assert/strict';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, '../../../../../../..');
const spec = JSON.parse(await readFile(path.join(here, 'large-checks.json'), 'utf8'));
const store = '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/';
const constant = async (file, name) => {
  const source = await readFile(path.join(root, store, file), 'utf8');
  const match = new RegExp('const ' + name + ': usize = ([0-9_]+);').exec(source);
  assert.ok(match, name);
  return Number(match[1].replaceAll('_', ''));
};
const maximum = (await constant('🎮️one-item/🦀️.rs', 'ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES') - await constant('🧬️snapshot-clone/✏️config-apply/🦀️.rs', 'CONFIG_EDIT_RETAINED_BASELINE_BYTES')) / 4;
assert.equal(maximum, 229376);
assert.equal(spec.requirementCount + spec.baselineFindings, 2001);
for (const locale of ['en', 'de']) {
  const findings = [{severity:'warning', code:'meta.empty_title', message:locale === 'en' ? 'program title is empty' : 'Der Programmtitel ist leer', register:'meta'}];
  for (let index = 1; index <= spec.requirementCount; index++) {
    const id = spec.idPrefix + String(index).padStart(6, '0');
    const message = locale === 'en' ? 'requirement ' + id + ' is not linked to elements or functions' : 'Anforderung ' + id + ' ist weder mit Elementen noch mit Funktionen verknüpft';
    findings.push({severity:'warning', code:'requirement.orphan', message, entityId:id, register:'requirements'});
  }
  const encode = value => new TextEncoder().encode(JSON.stringify(value)).length;
  let used = encode({total:findings.length, findings:[]});
  let kept = 0;
  for (const finding of findings) { const bytes = encode(finding) + 1; if (used + bytes <= maximum) { used += bytes; kept++; } }
  const fullBytes = encode({total:findings.length, findings});
  assert.ok(fullBytes > maximum);
  assert.ok(kept < findings.length);
  console.log(locale + ': ' + fullBytes + ' modeled bytes, ' + kept + '/' + findings.length + ' records within ' + maximum + ' bytes');
}
