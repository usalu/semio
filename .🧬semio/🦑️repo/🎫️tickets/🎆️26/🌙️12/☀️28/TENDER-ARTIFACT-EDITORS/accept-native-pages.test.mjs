import { strict as assert } from 'node:assert';
import { test } from 'node:test';
import { join } from 'node:path';
import { readFile } from 'node:fs/promises';
import { acceptance } from './accept-native-pages.mjs';

const fixture = JSON.parse(await readFile(new URL('./accept-native-pages.json', import.meta.url), 'utf8'));

for (const install of [false, true]) test(`ordered acceptance, install=${install}`, async () => {
  const calls = [];
  const io = { publish: async (...args) => calls.push(args), start: async () => 'http://127.0.0.1:1234/', smoke: async url => calls.push(['smoke', url]), stop: async () => calls.push(['stop']) };
  await acceptance(io, { source: 'source', candidate: 'candidate', checkout: 'checkout', baseline: 'baseline', install });
  assert.deepEqual(calls, [
    ['source', 'candidate'], ['source', 'candidate', '--verified-preview', join('candidate', '.static-site.json'), '--dry-run'],
    ['smoke', 'http://127.0.0.1:1234/'], ['stop'],
    ['source', 'candidate', '--verified-preview', join('candidate', '.static-site.json'), '--dry-run'],
    ['source', 'checkout', '--baseline', 'baseline', '--verified-preview', join('candidate', '.static-site.json'), '--dry-run'],
    ...(install ? [['source', 'checkout', '--baseline', 'baseline', '--verified-preview', join('candidate', '.static-site.json')]] : []),
  ]);
  const stages = calls.map((args, index) => args[0] === 'smoke' ? 'smoke' : args[0] === 'stop' ? 'stop' : args[1] === 'checkout' ? (args.includes('--dry-run') ? 'checkTarget' : 'install') : index === 0 ? 'stage' : index === 1 ? 'checkCandidate' : 'recheckCandidate');
  assert.deepEqual(stages, fixture[install ? 'install' : 'dryRun']);
});

test('smoke failure closes server and cannot install', async () => {
  const calls = [];
  const io = { publish: async (...args) => calls.push(args), start: async () => 'origin', smoke: async () => { throw Error('smoke failed'); }, stop: async () => calls.push(['stop']) };
  await assert.rejects(acceptance(io, { source: 'source', candidate: 'candidate', checkout: 'checkout', install: true }), /smoke failed/);
  assert.equal(calls.at(-1)[0], 'stop');
  assert.equal(calls.some(args => args[1] === 'checkout'), false);
});

for (const failing of [1, 2, 3, 4]) test(`publication failure ${failing} cannot install`, async () => {
  let count = 0;
  const calls = [];
  const io = { publish: async (...args) => { calls.push(args); if (++count === failing) throw Error('refused'); }, start: async () => 'origin', smoke: async () => {}, stop: async () => {} };
  await assert.rejects(acceptance(io, { source: 'source', candidate: 'candidate', checkout: 'checkout', install: true }), /refused/);
  assert.equal(calls.some(args => args[1] === 'checkout' && !args.includes('--dry-run')), false);
});
