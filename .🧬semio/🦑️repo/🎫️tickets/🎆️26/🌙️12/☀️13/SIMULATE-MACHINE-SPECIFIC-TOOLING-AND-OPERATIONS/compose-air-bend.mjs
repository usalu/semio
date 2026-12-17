import fs from 'node:fs';
import path from 'node:path';
import { applyPatch, createTwoFilesPatch, parsePatch } from 'diff';

const root = '/Users/ueli/Documents/semio';
const ticket = path.dirname((await import('node:url')).fileURLToPath(import.meta.url));
const sections = ['types','builder','catalog','flow','flow-tests','sqlite','sqlite-ts','editor','admission','host','exhaustive','capability-law','app-law','sqlite-tests','native-archive-tests','census','world-tests'];
const files = new Map();
for (const section of sections) {
  for (const patch of parsePatch(fs.readFileSync(path.join(ticket, 'air-bend-' + section + '.patch'), 'utf8'))) {
    const name = (patch.oldFileName === '/dev/null' ? patch.newFileName : patch.oldFileName).slice(2);
    const file = path.join(root, name);
    const before = files.has(file) ? files.get(file) : fs.existsSync(file) ? fs.readFileSync(file, 'utf8') : '';
    const after = applyPatch(before, patch);
    if (after === false) throw Error(section + ': ' + name);
    files.set(file, after);
  }
}
let output = '';
for (const [file, after] of files) {
  const exists = fs.existsSync(file);
  const before = exists ? fs.readFileSync(file, 'utf8') : '';
  const name = path.relative(root, file);
  output += createTwoFilesPatch(exists ? 'a/' + name : '/dev/null', 'b/' + name, before, after, '', '', { context: 3 });
}
fs.writeFileSync(path.join(ticket, 'air-bend-combined.patch'), output);
console.log('Composed ' + files.size + ' files');
