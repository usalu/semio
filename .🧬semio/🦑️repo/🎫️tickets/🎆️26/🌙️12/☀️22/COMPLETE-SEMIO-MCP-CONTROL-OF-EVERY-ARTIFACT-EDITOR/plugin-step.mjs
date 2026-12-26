// 🧩️ One plugin on this machine, from the component a worker built: describe it on the source's app channel, prepare its actor image, check the pair and hash everything. No path of any machine: <bun> plugin-step.mjs <source tree> <plugin id> <out folder> <component.wasm> <semio-plugin-describe>
// Needs: the tree with its node_modules and the descriptor emitter built once from the same tree (🖨️describe, profile prototype). The component comes from one worker build (cargo build of the package, --configuration=prototype --target=wasm32-wasip2; its hash differs from a local build and is compared with none). One plugin at a time. The tree is not written.
// Output <out>/<plugin>/: 📦️component.wasm, 📦️actor.semio, 🔣️.json, 🛂️.descriptor.semio, hashes.json {pluginId, packageId, cratePath, appChannelVersion, peakMiB, sha256: {file: hex}}; exit 0 only with all five.
import {spawnSync} from 'node:child_process'
import {createHash} from 'node:crypto'
import {copyFileSync, mkdirSync, readFileSync, rmSync, writeFileSync} from 'node:fs'
import {join, resolve} from 'node:path'

const [tree, id, outRoot, component, emitter] = process.argv.slice(2)
if (!emitter) throw Error('usage: plugin-step.mjs <source tree> <plugin id> <out folder> <component.wasm> <semio-plugin-describe>')
const source = resolve(tree), out = join(resolve(outRoot), id), mode = 'prototype'
const load = path => import(join(source, path))
const library = '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library'
const plugin = '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin'
const [cargo, stage, pairs] = await Promise.all([
  load(`${library}/⚡️caching/🦀️cargo/🟦️.ts`),
  load(`${plugin}/🖨️describe/🧩️component-stage/🟦️.ts`),
  load(`${plugin}/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts`),
])
const guard = spawnSync('python3', [join(import.meta.dirname, 'view-guard.py'), 'check', source], {encoding: 'utf8'})
if (guard.status !== 0) throw Error(guard.stderr)
if (resolve(outRoot).startsWith(source + '/')) throw Error('nothing may be written into the source tree')
const channel = (await load(`${plugin}/📇️registry/🧬️schema/🟦️.ts`)).REGISTRY_HOST_APP_CHANNEL_VERSION
const passes = cargo.componentPassPlanV1(source, new Set([id]), mode).passes
const pass = passes.find(candidate => candidate.packages.some(row => stage.componentStageTargetV1(source, row.manifest).pluginId === id))
if (!pass) throw Error(`the tree has no component package of ${id}`)
const target = pass.packages.map(row => stage.componentStageTargetV1(source, row.manifest)).find(candidate => candidate.pluginId === id)
rmSync(out, {recursive: true, force: true})
mkdirSync(out, {recursive: true})
copyFileSync(resolve(component), join(out, '📦️component.wasm'))
const command = [resolve(emitter), 'describe', join(out, '📦️component.wasm'), '--out', out, '--prepare-actor']
const measured = process.platform === 'darwin' ? ['/usr/bin/time', '-l', ...command] : command
const described = spawnSync(measured[0], measured.slice(1), {cwd: source, encoding: 'utf8', maxBuffer: 1 << 26})
process.stdout.write(described.stdout ?? '')
process.stderr.write(described.stderr ?? '')
if (described.status !== 0) throw Error(`semio-plugin-describe ended ${described.status ?? described.signal}`)
const peak = /(\d+)\s+maximum resident set size/u.exec(described.stderr ?? '')
const peakMiB = peak ? Math.round(Number(peak[1]) / 2 ** 20) : null
const jsonBytes = readFileSync(join(out, '🔣️.json')), packBytes = readFileSync(join(out, '🛂️.descriptor.semio'))
const pair = pairs.verifySemanticDescriptorPairBytesV1(jsonBytes, packBytes)
const spoken = JSON.parse(jsonBytes).executionProtocol?.appChannelVersion
if (pair.pluginId !== id || pair.packageId !== target.packageId) throw Error(`the component describes ${pair.pluginId}`)
if (spoken !== channel) throw Error(`${id} describes app channel ${spoken}, the tree's host speaks ${channel}`)
const sha256 = Object.fromEntries(['📦️component.wasm', '📦️actor.semio', '🔣️.json', '🛂️.descriptor.semio'].map(name => [name, createHash('sha256').update(readFileSync(join(out, name))).digest('hex')]))
writeFileSync(join(out, 'hashes.json'), JSON.stringify({pluginId: id, packageId: target.packageId, cratePath: target.cratePath, appChannelVersion: channel, peakMiB, sha256}, null, 1))
console.log(`${id}: descriptor of app channel ${channel} and actor image in ${out}, description peak ${peakMiB ?? '?'} MiB`)
