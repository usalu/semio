import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { readFileSync, readdirSync, existsSync } from 'node:fs';
import { dirname, resolve } from 'node:path';

const require = createRequire(resolve('package.json'));
const toml = require('@iarna/toml');
const fixture = JSON.parse(readFileSync(new URL('./emitter-runtime-dependencies.fixture.json', import.meta.url), 'utf8'));
const base = '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧠️interpreter';
for (const [part, location] of [['runtime', '🏃️runtime'], ['imports', '🚪️io/📞️imports']]) {
  const parsed = toml.parse(readFileSync(`${base}/${location}/📦️packages/🦀️rust/Cargo.toml`, 'utf8'));
  assert.equal(parsed.dependencies['semio-os-kernel'], undefined, part);
  for (const name of fixture[part]) assert.equal(typeof parsed.dependencies[name]?.path, 'string', `${part}: ${name}`);
  const pending = [`${base}/${location}`];
  while (pending.length) for (const entry of readdirSync(pending.pop(), {withFileTypes: true, recursive: false})) {
    const file = `${entry.parentPath ?? entry.path}/${entry.name}`;
    if (entry.isDirectory() && entry.name !== 'node_modules') pending.push(file);
    else if (entry.isFile() && entry.name.endsWith('.rs')) assert.ok(!readFileSync(file, 'utf8').includes('semio_os_kernel'), file);
  }
}
const kernel = readFileSync('🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust/🦀️.rs', 'utf8');
const vcs = readFileSync('🧰️framework/🛍️products/💻️os/🔨️modules/🌿️vcs/🦀️.rs', 'utf8');
const spr = readFileSync('🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🦀️.rs', 'utf8');
assert.ok(kernel.includes('pub use semio_os_vcs as os_vcs;'));
assert.ok(kernel.includes('pub use semio_os_identity as os_identity;'));
assert.ok(kernel.includes('pub use crate::os_spr::*;'));
assert.ok(vcs.includes('pub use semio_os_vcs_entity_identity as entity_identity;'));
assert.ok(spr.includes('pub use semio_os_channel as channel;'));
assert.ok(spr.includes('admit_guest_channel_version, CHANNEL_MISMATCH_CODE'));
assert.ok(spr.includes('CHANNEL_VERSION, DOCUMENT_ARCHIVE_MAXIMUM_BYTES'));
const seen = new Set(), pending = [resolve('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/📦️packages/🦀️rust/Cargo.toml')];
while (pending.length) {
  const file = pending.pop();
  if (seen.has(file)) continue;
  seen.add(file);
  const value = toml.parse(readFileSync(file, 'utf8'));
  assert.ok(!fixture.excluded.includes(value.package?.name), value.package?.name);
  let workspaceFile;
  if (value.package?.workspace) workspaceFile = resolve(dirname(file), value.package.workspace, 'Cargo.toml');
  else for (let dir = dirname(file); ; dir = dirname(dir)) {
    const candidate = resolve(dir, 'Cargo.toml');
    if (existsSync(candidate) && toml.parse(readFileSync(candidate, 'utf8')).workspace) { workspaceFile = candidate; break; }
    assert.notEqual(dir, dirname(dir), file);
  }
  const workspace = toml.parse(readFileSync(workspaceFile, 'utf8')).workspace;
  for (const section of [value, ...Object.values(value.target ?? {})]) for (const table of [section.dependencies, section['build-dependencies']]) {
    for (const [name, raw] of Object.entries(table ?? {})) {
      const workspaceRef = typeof raw === 'object' && raw.workspace;
      const dep = workspaceRef ? workspace?.dependencies?.[name] : raw;
      if (dep && typeof dep === 'object' && dep.path) pending.push(resolve(dirname(workspaceRef ? workspaceFile : file), dep.path, 'Cargo.toml'));
    }
  }
}
console.log(`Direct owner, forwarding and independent local closure checks passed (${seen.size} packages)`);
