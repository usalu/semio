import { readFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import assert from 'node:assert/strict';
import { fileURLToPath } from 'node:url';
const root = new URL('.', import.meta.url);
const cases = JSON.parse(readFileSync('🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/📊️table-keyboard/🔣️.json'));
for (const v of cases) {
  const args = [v.key,v.row,v.column,v.rows,v.columns,...['ctrl','meta','shift','alt','dirty','composing'].map(k=>v[k]?'1':'0'),v.caret,v.anchor,v.length,...(v.end ?? ['none', 'none'])].map(String);
  const result = execFileSync(fileURLToPath(new URL('🗑️generated/table-keyboard-check', root)), args, {encoding:'utf8'}).trim();
  assert.equal(result, v.target === null ? 'none' : v.target.join(','), JSON.stringify(v));
}
console.log('Portable table-keyboard vectors passed actual Rust navigation');
