import assert from 'node:assert/strict';
import { mkdir, mkdtemp, rm, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { snapshotSite } from './static-site-seal.mjs';
import { selectThumbnailSite } from './thumbnail-selection.mjs';

const root = await mkdtemp(join(fileURLToPath(new URL('./🗑️generated/', import.meta.url)), 'thumbnail-selection-test-'));
try {
  const capture = 'a'.repeat(64), candidate = 'candidate', sealName = 'candidate.json', output = 'thumbnail-run';
  const options = { candidate, sealName, capture, output };
  await mkdir(join(root, candidate));
  await writeFile(join(root, candidate, 'index.html'), 'sealed');
  const seal = { ...await snapshotSite(join(root, candidate), capture), site: candidate };
  await writeFile(join(root, sealName), JSON.stringify(seal));
  const selected = await selectThumbnailSite(root, options);
  assert.equal(selected.verified.sha256, seal.sha256);
  await assert.rejects(selectThumbnailSite(root, { ...options, candidate: '../escape' }));
  await assert.rejects(selectThumbnailSite(root, { ...options, output: '../escape' }));
  await assert.rejects(selectThumbnailSite(root, { ...options, capture: 'b'.repeat(64) }));
  await writeFile(join(root, sealName), JSON.stringify({ ...seal, site: 'another' }));
  await assert.rejects(selectThumbnailSite(root, options));
  await writeFile(join(root, sealName), JSON.stringify(seal));
  await mkdir(join(root, output));
  await assert.rejects(selectThumbnailSite(root, options));
  await rm(join(root, output), { recursive: true });
  await writeFile(join(root, candidate, 'index.html'), 'changed');
  await assert.rejects(selectThumbnailSite(root, options));
  console.log('selection dry run and six refusal cases passed');
} finally { await rm(root, { recursive: true, force: true }); }
