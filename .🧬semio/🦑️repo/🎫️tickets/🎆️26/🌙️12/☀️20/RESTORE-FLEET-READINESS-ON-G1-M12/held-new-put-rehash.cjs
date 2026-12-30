/* Independently rehash preserved blobs without reading live source. */
const fs = require('node:fs');
const path = require('node:path');
const crypto = require('node:crypto');
const batch = Number(process.argv[2]); if (!Number.isInteger(batch) || batch < 0 || batch > 3) throw Error('batch');
const base = path.join(require('node:os').homedir(), '.local/share/semio/replica-recovery/g1-m12-20261227-put-working-1038-' + batch);
const hash = (p, max) => {
  const before = fs.lstatSync(p);
  if (!before.isFile() || before.size > max) throw Error('unexpected artifact');
  const fd = fs.openSync(p, fs.constants.O_RDONLY | fs.constants.O_NOFOLLOW);
  try {
    const same = a => a.dev === before.dev && a.ino === before.ino && a.size === before.size && a.mtimeMs === before.mtimeMs && a.ctimeMs === before.ctimeMs;
    if (!same(fs.fstatSync(fd))) throw Error('artifact changed');
    const digest = crypto.createHash('sha256'); const buffer = Buffer.alloc(65536); let count = 0;
    for (;;) { const n = fs.readSync(fd, buffer, 0, buffer.length, null); if (!n) break; count += n; if (count > max) throw Error('size cap'); digest.update(buffer.subarray(0,n)); }
    if (count !== before.size || !same(fs.fstatSync(fd)) || !same(fs.lstatSync(p))) throw Error('artifact changed');
    return {sha256:digest.digest('hex'),bytes:count};
  } finally { fs.closeSync(fd); }
};
const summary = JSON.parse(fs.readFileSync(path.join(base,'summary.json'),'utf8'));
const rows = fs.readFileSync(path.join(base,'working.jsonl'),'utf8').trimEnd().split('\n').map(JSON.parse);
const results = rows.filter(r => r.phase === 'result');
if (results.length !== summary.rows || new Set(results.map(r => r.path)).size !== summary.rows || !summary.indexAndPolicyStable) throw Error('incomplete evidence');
const intents = new Map(rows.filter(r => r.phase === 'intent').map(r => [r.blob,r.path]));
let verified = 0, bytes = 0; const artifacts = new Set();
for (const row of results) if (row.artifact) {
  if (!/^\d{4}\.blob$/.test(row.artifact) || intents.get(row.artifact) !== row.path || artifacts.has(row.artifact)) throw Error('artifact provenance');
  artifacts.add(row.artifact);
  const actual = hash(path.join(base,row.artifact),8*1024*1024);
  if (actual.bytes !== row.artifactBytes) throw Error('artifact size');
  if (row.status === 'preserved') {
    if (actual.bytes !== row.working.bytes || actual.sha256 !== row.working.sha256) throw Error('digest mismatch');
    verified++; bytes += actual.bytes;
  }
}
const names = fs.readdirSync(base).filter(x => x.endsWith('.blob'));
if (names.length !== artifacts.size || names.some(x => !artifacts.has(x)) || verified !== (summary.status.preserved || 0) || bytes !== summary.preservedBytes) throw Error('unrecorded artifact');
console.log(JSON.stringify({batch,verified,bytes,artifacts:names.length,status:summary.status,indexAndPolicyStable:summary.indexAndPolicyStable}));
