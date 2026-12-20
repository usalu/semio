import { strict as assert } from 'node:assert';
import { mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawnSync } from 'node:child_process';
const root = dirname(fileURLToPath(import.meta.url)), dir = join(root, '🗑️generated/component-gate-smoke');
rmSync(dir, { recursive: true, force: true }); mkdirSync(dir, { recursive: true });
try {
  const artifact = join(dir, 'fixture.wasm'), output = join(dir, 'cargo.jsonl'), pkg = 'semio-example-component';
  const record = { reason: 'compiler-artifact', package_id: 'fixture', target: { name: 'semio_example_component', crate_types: ['cdylib'] }, filenames: [artifact], fresh: false };
  const run = () => spawnSync(process.execPath, [join(root, 'verify-native-component.mjs'), pkg, artifact, output], { encoding: 'utf8' });
  writeFileSync(artifact, Buffer.from([0, 97, 115, 109, 13, 0, 1, 0]));
  writeFileSync(output, [record, { reason: 'build-finished', success: true }].map(JSON.stringify).join('\n'));
  const good = run(); assert.equal(good.status, 0, good.stderr); assert.equal(JSON.parse(good.stdout).bytes, 8);
  writeFileSync(output, [record, { reason: 'build-finished', success: false }].map(JSON.stringify).join('\n')); assert.notEqual(run().status, 0);
  writeFileSync(output, [{ ...record, filenames: [join(dir, 'other.wasm')] }, { reason: 'build-finished', success: true }].map(JSON.stringify).join('\n')); assert.notEqual(run().status, 0);
  writeFileSync(output, [record, { reason: 'build-finished', success: true }].map(JSON.stringify).join('\n')); writeFileSync(artifact, 'bad'); assert.notEqual(run().status, 0);
  console.log('component verifier accepts matching synthetic records and rejects failed cargo, wrong path and invalid header');
} finally { rmSync(dir, { recursive: true, force: true }); }
