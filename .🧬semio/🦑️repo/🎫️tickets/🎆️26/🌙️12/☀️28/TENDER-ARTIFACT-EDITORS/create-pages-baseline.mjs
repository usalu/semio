import { constants } from 'node:fs';
import { lstat, open, readFile, realpath, writeFile } from 'node:fs/promises';
import { createHash } from 'node:crypto';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const ticket = dirname(fileURLToPath(import.meta.url));
const checkout = resolve(ticket, '../../../../../../../../tender.semio-tech.com');
const output = join(ticket, '🗑️generated', 'tender-pages-baseline.json');
const names = ['.nojekyll', 'app.js', 'app.webmanifest', 'gaeb-order.schema.json', 'index.html', 'mark.svg', 'offline.js', 'pdf-license.txt', 'pdf-renderer.js', 'pdf-worker.js', 'sia-replies.schema.json', 'sia-set.schema.json', 'style.css', 'tendering.schema.json', 'worker.js'];
const args = process.argv.slice(2);
if (args.length > 1 || (args.length && args[0] !== '--write')) throw Error('Usage: create-pages-baseline.mjs [--write]');
if ((await realpath(checkout)) !== checkout || !(await lstat(checkout)).isDirectory()) throw Error('Exact non-symlink checkout required');
const receipt = join(checkout, '.static-site.json');
try { await lstat(receipt); throw Error('Checkout already has a static-site receipt'); } catch (error) { if (error.code !== 'ENOENT') throw error; }
const source = await readFile(join(ticket, 'verification.md'), 'utf8');
const lines = source.split(/\r?\n/u);
const heading = lines.indexOf('| Pages file | SHA-256 |');
if (heading < 0 || lines.indexOf('| Pages file | SHA-256 |', heading + 1) >= 0 || lines[heading + 1] !== '| --- | --- |') throw Error('Unique digest table required');
const rows = new Map();
for (let index = heading + 2; index < lines.length && lines[index].startsWith('|'); index++) {
  const match = /^\| ([^|]+) \| ([a-f0-9]{64}) \|$/u.exec(lines[index]);
  if (!match || rows.has(match[1])) throw Error('Invalid or duplicate historical digest row');
  rows.set(match[1], match[2]);
}
if (rows.size !== names.length || names.some(name => !rows.has(name))) throw Error('Historical managed file set changed');
async function readOriginal(name) {
  const path = join(checkout, name), before = await lstat(path);
  if (!before.isFile() || before.isSymbolicLink()) throw Error(`Original file required: ${name}`);
  const handle = await open(path, constants.O_RDONLY | (constants.O_NOFOLLOW ?? 0));
  try {
    const opened = await handle.stat();
    if (!opened.isFile() || opened.dev !== before.dev || opened.ino !== before.ino) throw Error(`File changed before opening: ${name}`);
    const bytes = await handle.readFile();
    const after = await handle.stat(), current = await lstat(path);
    if (!current.isFile() || current.isSymbolicLink() || current.dev !== opened.dev || current.ino !== opened.ino || after.size !== opened.size || after.mtimeMs !== opened.mtimeMs || bytes.length !== opened.size) throw Error(`File changed while reading: ${name}`);
    return bytes;
  } finally { await handle.close(); }
}
if ((await readOriginal('CNAME')).toString('utf8').trim() !== 'tender.semio-tech.com') throw Error('Exact Pages hostname required');
const files = [];
for (const name of names) {
  const bytes = await readOriginal(name), sha256 = createHash('sha256').update(bytes).digest('hex');
  if (sha256 !== rows.get(name)) throw Error(`Historical digest mismatch: ${name}`);
  files.push({ path: name, bytes: bytes.length, sha256 });
}
const text = `${JSON.stringify({ version: 1, host: 'tender.semio-tech.com', files }, null, 2)}\n`;
if (args[0] === '--write') {
  await writeFile(output, text, { flag: 'wx' });
  console.log(`Created ${output} after validating ${files.length} historical files.`);
} else console.log(`Validated ${files.length} historical files; no receipt written. SHA-256 ${createHash('sha256').update(text).digest('hex')}`);
