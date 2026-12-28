// 🔎 Checks one saved .glb, .gltf or .zip against its expected-facts JSON: glTF validator, three.js and @gltf-transform/core. Run: repo capacity run --memory=1024 -- repo tools exec --light bun -- <this file> <saved file> [expected.json]
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { basename, dirname, join, resolve } from 'node:path';
import { unzipSync } from 'fflate';
import { factsOf, makeIo, OUT, same, validateSaved } from './generate.ts';

const [, , savedArg, expectedArg] = process.argv;
if (!savedArg) {
  console.error('usage: check-saved.ts <file.glb|file.gltf|file.zip> [expected.json]');
  process.exit(2);
}
const saved = resolve(savedArg);
const expectedPath = expectedArg ? resolve(expectedArg) : saved.replace(/\.(glb|gltf|zip)$/, '.expected.json');
const expected = JSON.parse(readFileSync(expectedPath, 'utf8'));
const io = await makeIo();
let target = saved;
let bytes: Uint8Array | undefined;
if (saved.endsWith('.zip')) {
  const dir = join(OUT, 'check', basename(saved, '.zip'));
  rmSync(dir, { recursive: true, force: true });
  for (const [name, data] of Object.entries(unzipSync(new Uint8Array(readFileSync(saved))))) {
    const dest = join(dir, name);
    mkdirSync(dirname(dest), { recursive: true });
    writeFileSync(dest, data);
  }
  target = join(dir, expected.file);
  if (!existsSync(target)) throw new Error(`zip does not contain ${expected.file}`);
} else if (saved.endsWith('.glb')) {
  bytes = new Uint8Array(readFileSync(saved));
}
const validation = await validateSaved(target, bytes);
const got = await factsOf(io, target, bytes);
const rejected = Boolean(expected.rejectedByGltfTransform);
const checks: Array<[string, boolean, string]> = [
  ['validator errors', validation.errors === expected.validator?.errors, `${validation.errors} (expected ${expected.validator?.errors})`],
  ['validator messages', JSON.stringify(validation.messages) === JSON.stringify(expected.validator?.messages), validation.messages.join(',') || 'none'],
  ['gltf-transform facts', rejected ? Boolean(got.errors.gltfTransform) : same(expected.facts, got.gltfTransform), JSON.stringify(got.gltfTransform ?? got.errors.gltfTransform)],
  ['three.js facts', same(expected.threeFacts, got.three), expected.threeSkipped ? `skipped: ${expected.threeSkipped}` : JSON.stringify(got.three ?? got.errors.three)],
  ['libraries agree', rejected || got.diffs.length === 0, got.diffs.join(' | ') || 'yes'],
];
for (const [name, ok, detail] of checks) console.log(`${ok ? 'PASS' : 'FAIL'} ${name}: ${detail}`);
const failed = checks.filter(([, ok]) => !ok).length;
console.log(failed ? `FAILED ${failed} of ${checks.length} checks for ${basename(saved)}` : `PASSED all ${checks.length} checks for ${basename(saved)}`);
process.exit(failed ? 1 : 0);
