// 🧫️ source-stamp.mjs on a small tree: one changed byte changes the stamp, equal content gives the equal stamp anywhere, a descriptor output and a new mtime do not: node test-stamp.mjs
import {cpSync, mkdirSync, mkdtempSync, rmSync, utimesSync, writeFileSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {dirname, join} from 'node:path'
import assert from 'node:assert/strict'
import {sourceStampV1} from './source-stamp.mjs'

const base = mkdtempSync(join(tmpdir(), 'stamp-')), tree = join(base, 'a'), cache = join(base, 'cache.json')
const put = (path, text) => { mkdirSync(dirname(join(tree, path)), {recursive: true}); writeFileSync(join(tree, path), text) }
try {
  put('🧰️framework/x/🦀️.rs', 'fn a() {}\n')
  put('✏️s/p/Cargo.toml', '[package]\n')
  put('🌎️hub/c/🧩️component/🔣️.json', '{}')
  put('rust-toolchain.toml', '[toolchain]\n')
  const first = sourceStampV1(tree, cache)
  assert.equal(sourceStampV1(tree, cache), first, 'stable')
  cpSync(tree, join(base, 'b'), {recursive: true})
  assert.equal(sourceStampV1(join(base, 'b'), cache), first, 'equal content elsewhere')
  put('🌎️hub/c/🧩️component/🔣️.json', '{"described": true}')
  put('🌎️hub/c/🧩️component/🛂️.descriptor.semio', 'pack')
  put('✏️s/p/🧪️tests/case.json', '{}')
  assert.equal(sourceStampV1(tree, cache), first, 'descriptor outputs and test folders do not count')
  utimesSync(join(tree, '🧰️framework/x/🦀️.rs'), new Date(), new Date(Date.now() + 5000))
  assert.equal(sourceStampV1(tree, cache), first, 'a new mtime alone does not count')
  put('🧰️framework/x/🦀️.rs', 'fn b() {}\n')
  const changed = sourceStampV1(tree, cache)
  assert.notEqual(changed, first, 'one changed byte of equal length')
  put('✏️s/p/new.rs', '')
  assert.notEqual(sourceStampV1(tree, cache), changed, 'a new file')
  console.log('PASS: source stamp')
} finally { rmSync(base, {recursive: true, force: true}) }
