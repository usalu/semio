import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { fileURLToPath } from 'node:url';
import { applyPatch, parsePatch } from 'diff';

const root = '/Users/ueli/Documents/semio';
const ticket = path.dirname(fileURLToPath(import.meta.url));
const anchors = JSON.parse(fs.readFileSync(path.join(ticket, 'machine-planning-split-anchors.json'), 'utf8'));
const patches = parsePatch(fs.readFileSync(path.join(ticket, 'machine-planning-split.patch'), 'utf8'));
const checksum = (file) => fs.existsSync(file) ? crypto.createHash('sha256').update(fs.readFileSync(file)).digest('hex') : null;
const prepared = patches.map((patch) => {
  const name = (patch.oldFileName === '/dev/null' ? patch.newFileName : patch.oldFileName).slice(2);
  const file = path.join(root, name);
  if (!Object.hasOwn(anchors, name) || checksum(file) !== anchors[name]) throw Error('Source changed: ' + name);
  const before = fs.existsSync(file) ? fs.readFileSync(file, 'utf8') : '';
  const after = applyPatch(before, patch);
  if (after === false) throw Error('Patch does not apply: ' + name);
  return { name, file, after };
});
if (process.argv.includes('--check')) {
  console.log('Verified ' + prepared.length + ' anchored files');
  process.exit(0);
}
for (const item of prepared) {
  if (checksum(item.file) !== anchors[item.name]) throw Error('Source changed during application: ' + item.name);
  fs.mkdirSync(path.dirname(item.file), { recursive: true });
  fs.writeFileSync(item.file, item.after);
}
console.log('Applied ' + prepared.length + ' anchored files');
