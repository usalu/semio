#!/usr/bin/env node
// 🔬 Check whether the managed compiler ingress admits the proposed phase probe.
const { existsSync, readFileSync } = require('node:fs');
const path = require('node:path');
let root = __dirname;
while (!existsSync(path.join(root, 'rust-toolchain.toml'))) { const parent = path.dirname(root); if (parent === root) throw new Error('Repository root not found'); root = parent; }
const schema = JSON.parse(readFileSync(path.join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🚪️ingress/📥️arguments/📤️forwarding/🧬️schema/🔣️.json"), 'utf8'));
const policy = schema.definitions.Protocol.const;
const flags = ['-Ztime-passes'];
if (!policy.rustcDiagnosticFlags?.includes(flags[0])) { console.error('Managed Cargo ingress does not admit the phase diagnostic.'); process.exit(1); }
const args = ['cargo', '--store=shared', '--configuration=prototype', '--parallelism=1', '--', 'rustc', '--manifest-path', path.join(root, '✏️s', '🔌️plugins', '🏭️process', '🗿️artifacts', '🧊️process3d', 'Cargo.toml'), '--locked', '--target', 'wasm32-wasip2', '--package', 'semio-s-artifact-process-process3d-measure-records', '--lib', '--', ...flags];
if (!process.argv.includes('--run-after-production')) { console.log('Dry run: ' + JSON.stringify(['repo', ...args])); process.exit(0); }
const { spawnSync } = require('node:child_process');
const { mkdirSync, writeFileSync } = require('node:fs');
const status = spawnSync('repo', ['leases', 'status', '--json', '--all'], { cwd: root, encoding: 'utf8' });
if (status.status !== 0) { console.error('Cannot verify leases; refusing to run.'); process.exit(1); }
let leases; try { leases = JSON.parse(status.stdout); } catch { console.error('Cannot parse leases; refusing to run.'); process.exit(1); }
const stores = Array.isArray(leases) ? leases : [leases];
if (stores.length === 0 || !stores.every(store => Array.isArray(store.holders) && Array.isArray(store.waiters))) {
  console.error('Cannot identify current lease holders and waiters; refusing to run.');
  process.exit(1);
}
const current = stores.flatMap(store => [...store.holders, ...store.waiters]);
if (current.some(({ command, resource }) =>
  /playground:stage|playground-stage|dev process-matrix|native-build|cargo.*wasm32-wasip2/i.test(command ?? '')
  || resource?.startsWith('repo:compiler-writer:'))) {
  console.error('Potential live production build; refusing to run.');
  process.exit(1);
}
const output = path.join(__dirname, '🗑️generated', 'measure-time-passes.log');
mkdirSync(path.dirname(output), { recursive: true });
const result = spawnSync('repo', args, { cwd: root, encoding: 'utf8', maxBuffer: 128 * 1024 * 1024 });
writeFileSync(output, (result.stdout || '') + '\n' + (result.stderr || ''));
console.log('Phase output: ' + output);
process.exit(result.status ?? 1);
