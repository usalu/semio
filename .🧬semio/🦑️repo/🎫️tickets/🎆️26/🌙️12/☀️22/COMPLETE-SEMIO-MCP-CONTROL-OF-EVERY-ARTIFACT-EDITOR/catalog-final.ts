// 📇️ The full plugin catalog of one source tree from the descriptors of its own builds, without copying or writing the tree: the registry's own render reads the collected pairs in place of the committed ones.
// <bun> catalog-final.ts <source tree> <collected folder> <catalog out> [--partial]   (<collected>: the plugin-step.mjs folders, at any depth; each with an actor image also gets its location.local-test.json for live-final.py)
// --partial: only the plugins collected are required; the catalog is marked with PARTIAL.txt and is not for the landing.
// Refuses, naming each: a descriptor of another app channel than the host's, a changed file, two different pairs of one plugin, a roster plugin without one, anything the render leaves out, less than 50 packages or 100 kinds.
import {createHash} from 'node:crypto'
import {existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync} from 'node:fs'
import {dirname, join, relative, resolve} from 'node:path'

const partial = process.argv.includes('--partial')
const [tree, collectedRoot, outRoot] = process.argv.slice(2).filter(argument => argument !== '--partial')
if (!outRoot) throw Error('usage: catalog-final.ts <source tree> <collected folder> <catalog out>')
const source = resolve(tree), collected = resolve(collectedRoot), out = resolve(outRoot)
if (out.startsWith(source + '/')) throw Error('the catalog must not be written into the source tree')
const guard = Bun.spawnSync(['python3', join(import.meta.dirname, 'view-guard.py'), 'check', source])
if (guard.exitCode !== 0) { console.error(guard.stderr.toString()); process.exit(1) }
const plugin = '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin'
const library = '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library'
const load = (path: string) => import(join(source, path))
const projection = await load(`${plugin}/📇️registry/📽️projection/🟦️.ts`)
const inventory = await load(`${library}/📦️packages/🟦️typescript/📇️inventory/🟦️.ts`)
const {TAXONOMY} = await load('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🟦️.ts')
const channel = (await load(`${plugin}/📇️registry/🧬️schema/🟦️.ts`)).REGISTRY_HOST_APP_CHANNEL_VERSION
const roster: {owningPlugin: string; artifactKind: string}[] = JSON.parse(readFileSync(join(import.meta.dirname, 'editor-roster.json'), 'utf8')).artifactKinds
let wanted = new Set(roster.map(row => row.owningPlugin))
const problems: string[] = []
const fail = () => { if (problems.length) { console.error(`NO CATALOG (${problems.length}):\n${problems.join('\n')}`); process.exit(1) } }

const pairFiles = ['🔣️.json', '🛂️.descriptor.semio']
const taken = new Map<string, Buffer[]>()
const walk = (folder: string): string[] => existsSync(join(folder, '🔣️.json')) ? [folder] : readdirSync(folder, {withFileTypes: true}).filter(entry => entry.isDirectory()).flatMap(entry => walk(join(folder, entry.name)))
for (const folder of walk(collected)) {
  const pair = pairFiles.map(name => readFileSync(join(folder, name)))
  const descriptor = JSON.parse(pair[0]!.toString('utf8'))
  const id = descriptor.manifest.pluginId
  const spoken = descriptor.executionProtocol?.appChannelVersion
  if (spoken !== channel) problems.push(`${id}: descriptor of app channel ${spoken}, the host speaks ${channel} (${folder})`)
  if (existsSync(join(folder, 'hashes.json'))) {
    const hashes = JSON.parse(readFileSync(join(folder, 'hashes.json'), 'utf8')).sha256 as Record<string, string>
    for (const [name, digest] of Object.entries(hashes)) if (existsSync(join(folder, name)) && createHash('sha256').update(readFileSync(join(folder, name))).digest('hex') !== digest) problems.push(`${id}: ${name} is not the file the worker hashed (${folder})`)
  }
  const held = taken.get(id)
  if (held && !held.every((bytes, index) => bytes.equals(pair[index]!))) problems.push(`${id}: two different described pairs were collected`)
  taken.set(id, pair)
}
if (partial) wanted = new Set([...wanted].filter(id => taken.has(id)))
for (const id of [...wanted].sort()) if (!taken.has(id)) problems.push(`${id}: no described pair collected`)
fail()

// the descriptor of a plugin lies two folders above its component manifest
const overlay = new Map<string, Buffer>()
for (const pkg of inventory.discoverCatalogPackages(source, TAXONOMY, inventory.registryCatalogInputView(source, TAXONOMY))) {
  const manifest = String(pkg.manifestPath)
  const text = readFileSync(resolve(source, manifest), 'utf8')
  const id = /^\[package\.metadata\.component\]\s*\npackage\s*=\s*"semio:([^"]+)"/mu.exec(text)?.[1]
  if (!id || !taken.has(id)) continue
  const owner = relative(source, resolve(source, manifest, '../../..'))
  pairFiles.forEach((name, index) => overlay.set(join(owner, name).normalize('NFC'), taken.get(id)![index]!))
}
const native = inventory.registryCatalogInputView(source, TAXONOMY)
const key = (path: string) => relative(source, resolve(source, path)).normalize('NFC')
const read = new Set<string>()
const view = {
  entries: (path: string) => native.entries(path),
  kind: (path: string) => native.kind(path),
  readText: (path: string) => overlay.has(key(path)) ? (read.add(key(path)), overlay.get(key(path))!.toString('utf8')) : native.readText(path),
  readBytes: (path: string) => overlay.has(key(path)) ? (read.add(key(path)), overlay.get(key(path))!) : native.readBytes(path),
}
// which package roots the specific application's catalog holds: the publication its generated catalog carries
const publication = JSON.parse(readFileSync(join(source, '✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/📣️publication.json'), 'utf8'))
const {files, entries, diagnostics} = projection.renderCatalogFiles(source, view, 'exclude', publication)
for (const row of diagnostics.filter((row: {pluginId: string}) => !partial || wanted.has(row.pluginId))) problems.push(`${row.pluginId}: left out by the registry, ${row.code}${row.descriptorChannel === undefined ? '' : ` (app channel ${row.descriptorChannel}, host ${row.hostChannel})`}${row.dependency ? ` (needs ${row.dependency})` : ''}`)
const listed = new Set(entries.map((entry: {pluginId: string}) => entry.pluginId))
for (const id of [...wanted].sort()) if (!listed.has(id)) problems.push(`${id}: not in the catalog`)
const unread = [...overlay.keys()].filter(path => path.endsWith('🔣️.json') && !read.has(path))
for (const path of unread) problems.push(`the render never read the collected ${path}`)
const kinds = new Set([...taken].filter(([id]) => listed.has(id)).flatMap(([, pair]) => (JSON.parse(pair[0]!.toString('utf8')).manifest.apps ?? []).filter((app: {role: string}) => app.role === 'editor').map((app: {dialect: {artifactKind: string}}) => app.dialect.artifactKind)))
for (const row of roster) if (wanted.has(row.owningPlugin) && !kinds.has(row.artifactKind)) problems.push(`${row.artifactKind}: no editor in the collected descriptors`)
fail()

rmSync(out, {recursive: true, force: true})
for (const [name, content] of Object.entries(files as Record<string, string>)) {
  const path = resolve(out, name)
  if (!path.startsWith(out + '/')) throw Error(`the render writes outside the catalog: ${name}`)
  mkdirSync(dirname(path), {recursive: true})
  writeFileSync(path, content)
}
for (const folder of walk(collected)) {
  if (!existsSync(join(folder, 'hashes.json')) || !existsSync(join(folder, '📦️actor.semio'))) continue
  const hashes = JSON.parse(readFileSync(join(folder, 'hashes.json'), 'utf8'))
  const preparedActor = {imageSha256: hashes.sha256['📦️actor.semio'], imageBytes: readFileSync(join(folder, '📦️actor.semio')).length}
  writeFileSync(join(folder, 'location.local-test.json'), JSON.stringify({version: 1, mode: 'prototype', models: [{pluginId: hashes.pluginId, cratePath: hashes.cratePath, root: folder, preparedActor}]}))
}
if (partial) writeFileSync(join(out, 'PARTIAL.txt'), `partial: ${[...wanted].sort().join(' ')}\n`)
console.log(`${partial ? 'PARTIAL ' : ''}catalog of ${listed.size} plugins (${[...wanted].filter(id => listed.has(id)).length} of ${wanted.size} packages, ${roster.filter(row => wanted.has(row.owningPlugin)).length} kinds), app channel ${channel}: ${out}`)
