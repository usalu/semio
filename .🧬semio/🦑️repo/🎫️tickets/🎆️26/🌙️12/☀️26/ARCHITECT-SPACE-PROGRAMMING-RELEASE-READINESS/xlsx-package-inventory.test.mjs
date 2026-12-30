import { readFile, stat } from 'node:fs/promises';
import path from 'node:path';
import assert from 'node:assert/strict';
import { fileURLToPath } from 'node:url';
const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, '../../../../../../..');
const fixture = JSON.parse(await readFile(path.join(here, 'xlsx-naming-package-laws.json'), 'utf8'));
const seen = new Set();
for (const item of fixture.packages) {
  const manifestPath = path.join(root, item.manifest);
  const manifest = await readFile(manifestPath, 'utf8');
  const workspace = /workspace = "([^"]+)"/.exec(manifest);
  assert.ok(workspace, item.manifest);
  const workspaceRoot = path.resolve(path.dirname(manifestPath), workspace[1]);
  const workspaceManifest = await readFile(path.join(workspaceRoot, 'Cargo.toml'), 'utf8');
  assert.ok(workspaceManifest.includes('"' + path.relative(workspaceRoot, path.dirname(manifestPath)).split(path.sep).join('/') + '"'), item.manifest);
  for (const match of manifest.matchAll(/path = "([^"]+)"/g)) await stat(path.resolve(path.dirname(manifestPath), match[1]));
  let bytes = 0;
  let lines = 0;
  assert.ok(item.files.length + 1 <= fixture.maxFiles, item.manifest);
  for (const name of item.files) {
    const source = path.join(root, item.root, name);
    assert.ok(!seen.has(source), source);
    seen.add(source);
    bytes += (await stat(source)).size;
    lines += (await readFile(source, 'utf8')).split('\n').length;
  }
  assert.ok(bytes <= fixture.limit, item.manifest + ': ' + bytes);
  assert.ok(lines <= fixture.maxLines, item.manifest + ': ' + lines + ' lines');
  console.log(item.manifest + ': ' + bytes + ' bytes');
}

const visited = new Set();
async function visit(file) {
  file = path.resolve(file);
  if (visited.has(file)) return;
  visited.add(file);
  const source = await readFile(file, 'utf8');
  const declaration = /(?:#\[[^\]\n]+\]\s*)*#\[path\s*=\s*"([^"\n]+\.rs)"\]\s*(?:#\[[^\]\n]+\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*;/g;
  for (const match of source.matchAll(declaration)) {
    if (!/#\[cfg\(test\)\]/.test(match[0])) await visit(path.resolve(path.dirname(file), match[1]));
  }
}
await visit(path.join(root, fixture.base));
let baseBytes = 0;
for (const file of visited) baseBytes += (await stat(file)).size;
assert.ok(baseBytes <= fixture.limit, 'base source closure: ' + baseBytes);
assert.ok(visited.size <= fixture.maxFiles, 'base files: ' + visited.size);
let baseLines = 0;
for (const file of visited) baseLines += (await readFile(file, 'utf8')).split('\n').length;
assert.ok(baseLines <= fixture.maxLines, 'base lines: ' + baseLines);
console.log('base explicit module closure: ' + baseBytes + ' bytes in ' + visited.size + ' files');
