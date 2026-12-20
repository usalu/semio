import { strict as assert } from 'node:assert';
import { mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { proof } from './renderer-source-proof';
const root = join(import.meta.dir, '🗑️generated/renderer-proof-test');
rmSync(root, { recursive: true, force: true }); mkdirSync(root, { recursive: true });
try {
  const pkg = (name: string, deps: string[]) => { const dir = join(root, name); mkdirSync(dir); writeFileSync(join(dir, 'Cargo.toml'), name); writeFileSync(join(dir, 'lib.rs'), name); return { name, manifest_path: join(dir, 'Cargo.toml'), dependencies: deps.map(d => ({path: join(root, d), kind: null})), targets: [{kind: ['lib'], src_path: join(dir, 'lib.rs')}] }; };
  const packages = [pkg('renderer', ['dependency']), pkg('dependency', []), pkg('unrelated', [])], metadata = [{workspace_root: root, packages}];
  const original = proof(root, metadata, 'renderer', 'toolchain');
  writeFileSync(join(root, 'unrelated', 'lib.rs'), 'unrelated changed'); assert.equal(proof(root, metadata, 'renderer', 'toolchain'), original);
  writeFileSync(join(root, 'dependency', 'lib.rs'), 'dependency changed'); assert.notEqual(proof(root, metadata, 'renderer', 'toolchain'), original);
  assert.notEqual(proof(root, metadata, 'renderer', 'new toolchain'), original);
  assert.throws(() => proof(root, [{workspace_root: root, packages: packages.slice(0, 1)}], 'renderer', 'toolchain'), /Unresolved local dependency/);
  console.log('renderer proof: unrelated edit ignored; reachable dependency, toolchain and missing closure detected');
} finally { rmSync(root, { recursive: true, force: true }); }
