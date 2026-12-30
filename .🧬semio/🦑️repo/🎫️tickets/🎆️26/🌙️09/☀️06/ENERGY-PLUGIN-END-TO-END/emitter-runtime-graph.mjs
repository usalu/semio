import { createRequire } from 'node:module';
import { readFileSync, existsSync } from 'node:fs';
import { dirname, resolve, relative } from 'node:path';
import assert from 'node:assert/strict';

const require = createRequire(resolve('package.json'));
const { parse } = require('smol-toml');
const root = resolve('.');
const start = resolve('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/📦️packages/🦀️rust/Cargo.toml');
const runtime = 'semio-plugin-interpreter-runtime';
const replacements = [
  '🧰️framework/🛍️products/💻️os/🔨️modules/🌿️vcs/🚪️io/💾️binary/🪪️entity-identity/📦️packages/🦀️rust/Cargo.toml',
  '🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️packages/🦀️rust/Cargo.toml',
  '🧰️framework/🛍️products/💻️os/🔨️modules/🪪️identity/📦️packages/🦀️rust/Cargo.toml',
].map(path => resolve(path));
const cache = new Map();
function manifest(path) {
  if (!cache.has(path)) cache.set(path, parse(readFileSync(path, 'utf8')));
  return cache.get(path);
}
function workspace(file, value) {
  if (value.package?.workspace) return resolve(dirname(file), value.package.workspace, 'Cargo.toml');
  for (let dir = dirname(file); ; dir = dirname(dir)) {
    const candidate = resolve(dir, 'Cargo.toml');
    if (existsSync(candidate) && manifest(candidate).workspace) return candidate;
    if (dir === dirname(dir)) throw Error('workspace missing: ' + file);
  }
}
function edges(file, simulated) {
  const m = manifest(file), wsfile = workspace(file, m), ws = manifest(wsfile).workspace;
  const tables = [m, ...Object.values(m.target ?? {})].flatMap(section => [section.dependencies, section['build-dependencies']]);
  const result = [];
  for (const [name, raw] of tables.flatMap(table => Object.entries(table ?? {}))) {
    if (simulated && m.package?.name === runtime && name === 'semio-os-kernel') continue;
    if (simulated === 2 && m.package?.name === 'semio-plugin-interpreter-imports' && name === 'semio-os-kernel') continue;
    const selected = typeof raw === 'object' && raw.workspace ? ws?.dependencies?.[name] : raw;
    const origin = typeof raw === 'object' && raw.workspace ? wsfile : file;
    if (selected && typeof selected === 'object' && selected.path) result.push(resolve(dirname(origin), selected.path, 'Cargo.toml'));
  }
  if (simulated && m.package?.name === runtime) result.push(...replacements);
  if (simulated === 2 && m.package?.name === 'semio-plugin-interpreter-imports') result.push(replacements[0], replacements[2]);
  return [...new Set(result)];
}
function closure(simulated) {
  const queue = [start], seen = new Set([start]), from = new Map();
  for (let i = 0; i < queue.length; i++) for (const next of edges(queue[i], simulated)) {
    if (!existsSync(next)) throw Error('missing local dependency: ' + next);
    if (!seen.has(next)) { seen.add(next); from.set(next, queue[i]); queue.push(next); }
  }
  const targets = queue.filter(path => ['semio-os-kernel', 'semio-os-store-engine', 'semio-os-store-engine-derived'].includes(manifest(path).package?.name));
  const paths = targets.map(end => { const path = []; for (let at = end; at; at = from.get(at)) path.push(manifest(at).package.name); return path.reverse(); });
  const kernelParents = queue.filter(path => edges(path, simulated).some(edge => manifest(edge).package?.name === 'semio-os-kernel')).map(end => { const path = []; for (let at = end; at; at = from.get(at)) path.push(manifest(at).package.name); return path.reverse(); });
  return { packages: queue.length, paths, kernelParents };
}
const before = closure(0), after = closure(1), afterBoth = closure(2);
const fixture = JSON.parse(readFileSync(new URL('./emitter-runtime-dependencies.fixture.json', import.meta.url), 'utf8'));
assert.equal(before.paths.length, 0, `unexpected local path to ${fixture.excluded.join(', ')}`);
console.log(JSON.stringify({version: 1, method: 'all local normal/build dependencies including optional and all target tables; dev excluded', before, after, afterBoth, replacementFiles: replacements.map(path => relative(root, path))}, null, 2));
