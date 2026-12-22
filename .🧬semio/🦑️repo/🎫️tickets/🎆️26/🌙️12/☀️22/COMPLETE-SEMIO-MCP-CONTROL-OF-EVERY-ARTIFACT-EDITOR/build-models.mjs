// 🏗️ Builds the missing component models of all editor plugins: one repo graph plan, one task at a time, disk watched.
// Usage: node build-models.mjs [plugin …]   State: 🗑️generated/G/build.json, log: 🗑️generated/G/build-all.log
import {spawn} from 'node:child_process'
import {readFileSync, writeFileSync, existsSync, mkdirSync, createWriteStream, statfsSync, renameSync, readdirSync} from 'node:fs'
import {join, resolve} from 'node:path'

const ticket = import.meta.dirname
export const repoRoot = resolve(ticket, '../../../../../../..')
const out = join(ticket, '🗑️generated', 'G')
mkdirSync(out, {recursive: true})
const roster = JSON.parse(readFileSync(join(ticket, 'editor-roster.json'), 'utf8'))
const models = join(repoRoot, '.cache/b/p/m/browser/prototype/component-models')

export function publishedPlugins() {
  const found = new Map()
  for (const key of existsSync(models) ? readdirSync(models) : []) {
    try {
      const head = JSON.parse(readFileSync(join(models, key, 'head.json'), 'utf8'))
      const descriptor = JSON.parse(readFileSync(join(models, key, head.generation, '🔣️.json'), 'utf8'))
      found.set(descriptor.manifest.pluginId, `${key}/${head.generation}`)
    } catch {}
  }
  return found
}

if (process.argv[1] === import.meta.filename) {
  const only = process.argv.slice(2)
  const owners = new Set(roster.artifactKinds.map(kind => kind.owningPlugin))
  const wanted = roster.plugins.filter(plugin => owners.has(plugin.pluginId) && (!only.length || only.includes(plugin.pluginId)))
  const pending = wanted.filter(plugin => !publishedPlugins().has(plugin.pluginId))
  const free = () => { const s = statfsSync(repoRoot); return s.bavail * s.bsize / 2 ** 30 }
  const state = join(out, 'build.json')
  const save = extra => {
    const published = publishedPlugins()
    writeFileSync(`${state}.next`, JSON.stringify({...extra, freeGiB: +free().toFixed(1), plugins: Object.fromEntries(wanted.map(plugin => [plugin.pluginId, published.get(plugin.pluginId) ?? null]))}, null, 1))
    renameSync(`${state}.next`, state)
    return published
  }
  const log = createWriteStream(join(out, 'build-all.log'), {flags: 'a'})
  const args = ['run-many', '--targets=component-model', `--projects=${pending.map(plugin => plugin.packageName).join(',')}`, '--configuration=prototype', '--parallel=1', '--output=stream', '--language=en']
  console.log(`building ${pending.length} models, free ${free().toFixed(1)} GiB`)
  const child = spawn('repo', args, {cwd: repoRoot, shell: process.platform === 'win32', stdio: ['ignore', 'pipe', 'pipe']})
  child.stdout.pipe(log, {end: false})
  child.stderr.pipe(log, {end: false})
  let seen = publishedPlugins().size
  const watch = setInterval(() => {
    const size = save({running: true}).size
    if (size !== seen) { seen = size; console.log(`published ${size}, free ${free().toFixed(1)} GiB`) }
    if (free() < 8) { console.log(`STOP disk ${free().toFixed(1)} GiB`); child.kill('SIGTERM') }
  }, 30000)
  child.on('close', status => {
    clearInterval(watch)
    const published = save({running: false, exit: status})
    console.log(`QUEUE DONE exit=${status} published=${wanted.filter(plugin => published.has(plugin.pluginId)).length}/${wanted.length}`)
  })
}
