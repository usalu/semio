// 📦️ Packs one component a fleet worker built into a local test model below its own folder, without touching the build copy or the live tree: bun fleet-pack.mjs <plugin> <component.wasm> <out folder> [<component to compare with>]
// Runs the descriptor emitter of native-models.mjs (.cache/native-mcp/models/t/prototype) under a capacity grant and writes the folder and location manifest a directly started gateway reads. Prints the hashes of component, descriptor and prepared actor.
import {spawnSync} from 'node:child_process'
import {createHash} from 'node:crypto'
import {copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync} from 'node:fs'
import {join, resolve} from 'node:path'

const [plugin, image, target, other] = process.argv.slice(2)
if (!target) throw Error('usage: bun fleet-pack.mjs <plugin> <component.wasm> <out folder> [<component to compare with>]')
const root = resolve(import.meta.dirname, '../../../../../../..')
const emitter = join(root, '.cache/native-mcp/models/t/prototype', `semio-plugin-describe${process.platform === 'win32' ? '.exe' : ''}`)
const rows = JSON.parse(readFileSync(join(root, '.cache/native-mcp/src/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🔌️plugins.json'), 'utf8'))
const row = (rows.plugins ?? rows).find(entry => entry.pluginId === plugin)
if (!row) throw Error(`No catalog row of ${plugin}`)
const sha = bytes => createHash('sha256').update(bytes).digest('hex')
const describe = (component, folder) => {
  rmSync(folder, {recursive: true, force: true})
  mkdirSync(folder, {recursive: true})
  const began = Date.now(), run = spawnSync('repo', ['capacity', 'run', `--memory=${process.env.MODEL_MEMORY ?? 1536}`, '--cpu=2', '--', emitter, 'describe', component, '--out', folder, '--prepare-actor'], {cwd: root, stdio: ['ignore', 'inherit', 'inherit']})
  if (run.status !== 0) throw Error(`emitter ended ${run.status}`)
  const report = {component, componentSha256: sha(readFileSync(component)), componentBytes: readFileSync(component).length, seconds: Math.round((Date.now() - began) / 1000)}
  for (const name of ['🔣️.json', '🛂️.descriptor.semio', '📦️actor.semio']) if (existsSync(join(folder, name))) report[name] = sha(readFileSync(join(folder, name)))
  return report
}
const folder = join(resolve(target), plugin)
const built = describe(resolve(image), folder)
copyFileSync(resolve(image), join(folder, '📦️component.wasm'))
const actor = existsSync(join(folder, '📦️actor.semio')) ? readFileSync(join(folder, '📦️actor.semio')) : undefined
writeFileSync(join(resolve(target), 'location.local-test.json'), JSON.stringify({version: 1, mode: 'prototype', models: [{pluginId: plugin, cratePath: row.cratePath, root: folder, ...(actor ? {preparedActor: {imageSha256: sha(actor), imageBytes: actor.length}} : {})}]}))
const report = {built, ...(other ? {compared: describe(resolve(other), join(resolve(target), 'compared'))} : {})}
writeFileSync(join(resolve(target), 'report.json'), JSON.stringify(report, null, 1))
console.log(JSON.stringify(report, null, 1))
