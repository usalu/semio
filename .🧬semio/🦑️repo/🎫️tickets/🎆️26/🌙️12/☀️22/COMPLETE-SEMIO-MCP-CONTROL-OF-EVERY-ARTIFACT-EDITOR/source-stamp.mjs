// 🔖️ The stamp of a source tree: sha256 over path and content of every file a component or the descriptor emitter can depend on. Committed descriptor pairs are outputs of a describe and do not count. Test folders reach no component. File hashes are cached by size and mtime.
import {createHash} from 'node:crypto'
import {mkdirSync, readFileSync, readdirSync, renameSync, statSync, writeFileSync} from 'node:fs'
import {dirname, join} from 'node:path'

const roots = ['🧰️framework', '✏️s', '🌎️hub']
const single = ['Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml', '.cargo/config.toml']
const counts = name => /\.(rs|toml|lock|json|wit|semio)$/u.test(name) && name !== '🛂️.descriptor.semio'
const skipped = new Set(['target', 'node_modules', '.git', '.cache', 'dist', '🧪️tests'])

export function sourceStampV1(source, cacheFile) {
  let cache = {}
  try { cache = JSON.parse(readFileSync(cacheFile, 'utf8'))[source] ?? {} } catch {}
  const files = []
  const walk = folder => {
    let entries
    try { entries = readdirSync(join(source, folder), {withFileTypes: true}) } catch { return }
    for (const entry of entries) {
      const path = `${folder}/${entry.name}`
      if (entry.isDirectory()) { if (!skipped.has(entry.name)) walk(path) }
      else if (entry.isFile() && counts(entry.name) && !(entry.name === '🔣️.json' && folder.endsWith('/🧩️component'))) files.push(path)
    }
  }
  roots.forEach(walk)
  files.push(...single)
  const next = {}, total = createHash('sha256')
  for (const path of files.sort()) {
    let facts
    try { facts = statSync(join(source, path), {bigint: true}) } catch { continue }
    const key = `${facts.size}:${facts.mtimeNs}:${facts.ctimeNs}`
    const held = cache[path]?.[0] === key ? cache[path][1] : createHash('sha256').update(readFileSync(join(source, path))).digest('hex')
    next[path] = [key, held]
    total.update(`${path}\0${held}\n`)
  }
  let all = {}
  try { all = JSON.parse(readFileSync(cacheFile, 'utf8')) } catch {}
  mkdirSync(dirname(cacheFile), {recursive: true})
  writeFileSync(`${cacheFile}.${process.pid}`, JSON.stringify({...all, [source]: next}))
  renameSync(`${cacheFile}.${process.pid}`, cacheFile)
  return total.digest('hex').slice(0, 16)
}

// node source-stamp.mjs <source tree> <cache file> prints the stamp
if (process.argv[1] === import.meta.filename) console.log(sourceStampV1(process.argv[2], process.argv[3]))
