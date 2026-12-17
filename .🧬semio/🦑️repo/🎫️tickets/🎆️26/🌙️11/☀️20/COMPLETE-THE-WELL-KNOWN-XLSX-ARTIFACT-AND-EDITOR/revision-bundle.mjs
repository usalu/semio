import { readFile, realpath, lstat } from 'node:fs/promises';
import { createHash } from 'node:crypto';
import { join, relative, isAbsolute, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const ticket = fileURLToPath(new URL('.', import.meta.url));
const expected = 'd0382fc6bc6da0d11bef8c74cc40b8c67990d98d2123ee634a2d1056e49d75b4';
const digest = data => createHash('sha256').update(data).digest('hex');
const requireValue = (condition, message) => { if (!condition) throw new Error(message); };
const hash = value => typeof value === 'string' && /^[a-f0-9]{64}$/.test(value);
const safe = name => typeof name === 'string' && name.length > 0 && !name.includes('\\') && !name.startsWith('/') && name.split('/').every(part => part && part !== '.' && part !== '..');

function untar(bytes) {
  const blobs = {};
  let offset = 0;
  while (offset + 512 <= bytes.length) {
    const header = bytes.subarray(offset, offset + 512);
    if (header.every(x => x === 0)) { requireValue(bytes.subarray(offset).every(x => x === 0), 'tar trailing bytes'); return blobs; }
    const name = header.subarray(0, 100).toString('ascii').replace(/\0.*$/, '');
    const sizeText = header.subarray(124, 136).toString('ascii').replace(/\0.*$/, '').trim();
    requireValue(hash(name) && /^[0-7]+$/.test(sizeText) && (header[156] === 0 || header[156] === 48), 'tar header');
    const size = parseInt(sizeText, 8);
    offset += 512;
    requireValue(Number.isSafeInteger(size) && offset + size <= bytes.length && !Object.hasOwn(blobs, name), 'tar extent or duplicate');
    const data = bytes.subarray(offset, offset + size);
    requireValue(digest(data) === name, 'tar member digest');
    blobs[name] = data.toString('base64');
    offset += Math.ceil(size / 512) * 512;
  }
  throw new Error('tar terminator');
}

async function regular(root, name) {
  requireValue(safe(name), 'unsafe path');
  const file = join(root, name);
  const stat = await lstat(file);
  requireValue(stat.isFile() && !stat.isSymbolicLink(), 'nonregular predecessor');
  const within = relative(await realpath(root), await realpath(file));
  requireValue(within && !within.startsWith('..' + '/') && within !== '..' && !isAbsolute(within), 'predecessor escapes root');
  return readFile(file);
}

export function verify(bundle, manifestBytes) {
  requireValue(Buffer.isBuffer(manifestBytes) && digest(manifestBytes) === expected, 'manifest digest');
  const manifest = JSON.parse(manifestBytes);
  const expectedEntries = manifest.entries.map(entry => ({path:entry.path, origin:entry.origin, state:entry.state, revisions:entry.chain_sha256 || [entry.candidate_sha256]})).sort((a,b) => a.path < b.path ? -1 : a.path > b.path ? 1 : 0);
  requireValue(JSON.stringify(bundle?.entries) === JSON.stringify(expectedEntries), 'manifest entries');
  requireValue(bundle && Object.keys(bundle).sort().join() === 'blobs,entries,source_manifest_sha256,version' && bundle.version === 1 && bundle.source_manifest_sha256 === expected && Array.isArray(bundle.entries) && bundle.blobs && typeof bundle.blobs === 'object' && !Array.isArray(bundle.blobs), 'bundle shape');
  const used = new Set(), paths = new Set();
  for (const entry of bundle.entries) {
    requireValue(Object.keys(entry).sort().join() === 'origin,path,revisions,state' && safe(entry.path) && !paths.has(entry.path) && ['FE','JOM','JTL','JTM'].includes(entry.origin) && ['file','observed_absent'].includes(entry.state) && Array.isArray(entry.revisions) && entry.revisions.length > 0, 'entry shape');
    paths.add(entry.path);
    requireValue((entry.revisions.at(-1) === null) === (entry.state === 'observed_absent'), 'entry state');
    for (const value of entry.revisions) if (value !== null) { requireValue(hash(value), 'revision hash'); used.add(value); }
  }
  requireValue(Object.keys(bundle.blobs).length === used.size, 'blob count');
  for (const [key, encoded] of Object.entries(bundle.blobs)) {
    requireValue(used.has(key) && typeof encoded === 'string', 'unexpected blob');
    const bytes = Buffer.from(encoded, 'base64');
    requireValue(bytes.toString('base64') === encoded && digest(bytes) === key, 'blob digest');
  }
  return true;
}

export async function assemble() {
  const manifestPath = join(ticket, '🗑️generated/cb/manifest.json');
  const manifestBytes = await readFile(manifestPath);
  requireValue(digest(manifestBytes) === expected, 'manifest digest');
  const manifest = JSON.parse(manifestBytes);
  requireValue(manifest.version === 1 && manifest.entries.length === 87 && manifest.journal_staged_count === 86 && manifest.archive === 'bundle.tar', 'manifest shape');
  const archive = await readFile(join(ticket, '🗑️generated/cb/bundle.tar'));
  requireValue(digest(archive) === manifest.archive_sha256, 'archive digest');
  const blobs = untar(archive);
  requireValue(Object.keys(blobs).length === manifest.blob_count, 'archive count');
  const entries = [];
  const watched = [];
  for (const entry of manifest.entries) {
    requireValue(safe(entry.path), 'unsafe source path');
    const revisions = entry.chain_sha256 || [entry.candidate_sha256];
    requireValue(revisions.at(-1) === entry.candidate_sha256 && (!entry.chain_sha256 || revisions[0] === entry.fe_sha256), 'revision chain');
    if (entry.chain_sha256 && entry.fe_sha256 !== null) {
      const data = await regular(manifest.fe_root, entry.path);
      requireValue(digest(data) === entry.fe_sha256, 'predecessor digest');
      blobs[entry.fe_sha256] = data.toString('base64');
      watched.push([entry.path, entry.fe_sha256]);
    }
    if (revisions.length === 3) {
      const data = await regular(join(ticket, '🗑️generated/json-issued-text-length'), 'value.rs');
      requireValue(digest(data) === revisions[1], 'intermediate digest');
      blobs[revisions[1]] = data.toString('base64');
    }
    entries.push({path: entry.path, origin: entry.origin, state: entry.state, revisions});
  }
  for (const [name, before] of watched) requireValue(digest(await regular(manifest.fe_root, name)) === before, 'predecessor drift');
  requireValue(digest(await readFile(manifestPath)) === expected && digest(await readFile(join(ticket, '🗑️generated/cb/bundle.tar'))) === manifest.archive_sha256, 'source drift');
  entries.sort((a,b) => a.path < b.path ? -1 : a.path > b.path ? 1 : 0);
  const bundle = {version:1, source_manifest_sha256:expected, entries, blobs:Object.fromEntries(Object.entries(blobs).sort(([a],[b]) => a < b ? -1 : a > b ? 1 : 0))};
  verify(bundle, manifestBytes);
  return bundle;
}
