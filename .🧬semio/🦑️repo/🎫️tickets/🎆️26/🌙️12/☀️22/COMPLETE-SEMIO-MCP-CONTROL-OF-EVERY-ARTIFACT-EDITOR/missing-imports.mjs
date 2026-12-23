// 🔎️ Lists the modules that the model build and the repository's components route import but a source root lacks. Usage: <bun> missing-imports.mjs <root>
import {existsSync, readFileSync, statSync} from 'node:fs'
import {dirname, join, relative, resolve} from 'node:path'

const root = resolve(process.argv[2])
const script = readFileSync(join(import.meta.dirname, 'native-models.mjs'), 'utf8')
const aliases = Object.fromEntries([...script.matchAll(/^const (library|plugin|process_) = [`']([^`']+)[`']/gmu)].map(([, name, path]) => [name, path]))
const entries = [...script.matchAll(/load\(`\$\{(\w+)\}([^`]+)`\)/gu)].map(([, name, path]) => aliases[name] + path)
entries.push(`${aliases.library}/🎛️commands/🚀️release/📜️script.ts`, `${aliases.plugin}/🏗️build/🧩️driver-stages/📜️script.ts`, '📜️script.ts')

const transpiler = new Bun.Transpiler({loader: 'ts'})
const seen = new Set(), missing = new Map()
const queue = entries.map(path => join(root, path))
while (queue.length) {
  const file = queue.pop()
  if (seen.has(file)) continue
  seen.add(file)
  if (!existsSync(file)) { if (!missing.has(file)) missing.set(file, 'entry'); continue }
  if (!/\.(ts|tsx|mjs|js)$/u.test(file)) continue
  for (const {path} of transpiler.scanImports(readFileSync(file, 'utf8').replace(/^#!.*/u, ''))) {
    if (!path.startsWith('.')) continue
    const target = resolve(dirname(file), path)
    if (existsSync(target) && statSync(target).isFile()) queue.push(target)
    else if (!existsSync(target + '.ts')) missing.set(target, relative(root, file))
    else queue.push(target + '.ts')
  }
}
for (const [target, from] of missing) console.log(`${relative(root, target)}  <=  ${from}`)
console.log(`${seen.size} modules reached, ${missing.size} missing below ${root}`)
