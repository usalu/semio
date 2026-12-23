// 🌊️ Builds plugin components of the build copy on fleet workers, one build per worker, all from one frozen source digest: bun fleet-wave.mjs --workers=<origin,…> [--folder=<source>] [--source=<digest>] [--jobs-only] [--out=<folder>] <plugin …>
// Without --source the folder (default: the build copy) is sent first, only what the store lacks. When the store dropped packs meanwhile the folder is sent once more; a folder that changed since then stops the wave, so freeze it (a set's src) for a long one. A worker that refuses (exit 2) gives its plugin back and pauses; after --refusals=<n> (default 20) refusals in a row it is left out. A failed build is not repeated.
// Each component lands in <out>/<package>/ with its Cargo log (digests verified by repo); status with times: <out>/wave.json. Then native-models.mjs packs every component on this Mac through its own MODEL_CARGO hook, one after another (--jobs-only leaves that out).
import {spawn} from 'node:child_process'
import {createWriteStream, existsSync, mkdirSync, readFileSync, renameSync, writeFileSync} from 'node:fs'
import {dirname, join, relative, resolve} from 'node:path'

const ticket = import.meta.dirname
const root = resolve(ticket, '../../../../../../..')
const option = (name, otherwise) => process.argv.slice(2).find(word => word.startsWith(`--${name}=`))?.slice(name.length + 3) ?? otherwise
const copy = resolve(option('folder', join(root, '.cache/native-mcp/src')))
const plugins = process.argv.slice(2).filter(word => !word.startsWith('--'))
const workers = option('workers', '').split(',').filter(Boolean)
const out = resolve(option('out', join(root, '.cache/f/remote-operations/wave')))
const refusals = Number(option('refusals', 20)), pause = Number(option('pause', 30)) * 1000
if (!plugins.length || !workers.length) throw Error('usage: bun fleet-wave.mjs --workers=<origin,…> [--source=<digest>] <plugin …>')
process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT = root
const library = '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library'
const {componentPassPlanV1} = await import(join(root, library, '⚡️caching/🦀️cargo/🟦️.ts'))
const jobs = componentPassPlanV1(copy, new Set(plugins), 'prototype').passes.flatMap(pass => pass.packages.map(row => ({package: row.name, manifest: resolve(row.manifest), workspace: relative(copy, dirname(pass.manifest)) || '.', target: pass.target})))
if (jobs.length !== plugins.length) throw Error(`${plugins.length} plugins named, ${jobs.length} components planned`)
mkdirSync(out, {recursive: true})
const state = {started: new Date().toISOString(), source: option('source'), jobs: {}, workers: {}}
const save = () => { writeFileSync(join(out, 'wave.json.next'), JSON.stringify(state, null, 1)); renameSync(join(out, 'wave.json.next'), join(out, 'wave.json')) }
const running = new Set()
let stopped = false, resend = false, sending = Promise.resolve()
for (const signal of ['SIGINT', 'SIGTERM']) process.on(signal, () => { stopped = true; for (const child of running) child.kill('SIGINT') })

const run = (words, log, onLine = () => {}, environment = {}) => new Promise(done => {
  const file = createWriteStream(log, {flags: 'a'}), child = spawn(words[0], words.slice(1), {cwd: root, stdio: ['ignore', 'pipe', 'pipe'], env: {...process.env, SEMIO_LANGUAGE: 'en', ...environment}})
  running.add(child)
  for (const stream of [child.stdout, child.stderr]) { let rest = ''; stream.on('data', chunk => { file.write(chunk); const lines = (rest + chunk).split('\n'); rest = lines.pop(); lines.forEach(onLine) }) }
  child.on('close', code => { running.delete(child); file.end(); done(code ?? 130) })
})

async function build(job, worker) {
  const fresh = !state.source || resend
  if (!fresh) return ask(job, worker, state.source)
  const turn = sending
  let release
  sending = new Promise(done => { release = done })
  await turn
  try { return await ask(job, worker, !state.source || resend ? copy : state.source) } finally { release() }
}

async function ask(job, worker, source) {
  const folder = join(out, job.package)
  mkdirSync(folder, {recursive: true})
  writeFileSync(join(folder, 'manifest.txt'), job.manifest)
  const row = state.jobs[job.package] = {state: 'asked', worker, since: new Date().toISOString()}
  save()
  const asked = Date.now()
  let accepted
  const code = await run(['repo', 'fleet', 'run', `--on=${worker}`, '--platform=darwin-arm64', 'cargo', 'carried', `--source=${source}`, '--action=build', '--configuration=prototype', `--target=${job.target}`, `--packages=${job.package}`, '--lib', `--output=${folder}`, job.workspace], join(folder, 'run.log'), line => {
    const sent = /--source=([0-9a-f]{64})/u.exec(line)
    if (sent && state.source && state.source !== sent[1]) { stopped = true; console.error('stopped: the source folder changed during the wave'); for (const child of running) child.kill('SIGINT') }
    if (sent) { state.source ??= sent[1]; resend = false; save() }
    if (/the content store lacks or changed the blob/u.test(line)) resend = true
    if (!accepted && /accepted by/u.test(line)) { accepted = Date.now(); row.state = 'building'; row.waited = Math.round((accepted - asked) / 1000); save() }
  })
  Object.assign(row, {state: code === 0 ? 'built' : code === 2 ? 'refused' : 'failed', exit: code, seconds: Math.round((Date.now() - (accepted ?? asked)) / 1000)})
  save()
  console.log(`${new Date().toTimeString().slice(0, 8)} ${job.package} on ${worker}: ${row.state} after ${row.seconds} s`)
  return code
}

const open = [...jobs]
if (!state.source) {
  while (!state.source && !stopped) { const job = open[0]; if (await build(job, workers[0]) !== 2) open.shift(); if (!state.source) await new Promise(next => setTimeout(next, pause)) }
}
await Promise.all(workers.map(async worker => {
  let turned = 0
  while (!stopped && turned < refusals) {
    const job = open.shift()
    if (!job) { if (Object.values(state.jobs).some(row => ['asked', 'building'].includes(row.state))) { await new Promise(next => setTimeout(next, 5000)); continue } return }
    if (await build(job, worker) !== 2) { turned = 0; continue }
    turned++
    open.push(job)
    state.workers[worker] = {refused: turned}
    await new Promise(next => setTimeout(next, pause))
  }
}))
state.compiled = new Date().toISOString()
save()
const built = jobs.filter(job => state.jobs[job.package]?.state === 'built')
if (!process.argv.includes('--jobs-only') && !stopped) for (const plugin of plugins) {
  const job = jobs.find(row => row.package === `semio-hub-${plugin}-component`) ?? jobs.find(row => !plugins.some(name => row.package === `semio-hub-${name}-component`))
  if (!job || !built.includes(job)) continue
  const began = Date.now(), code = await run([process.execPath, join(ticket, 'native-models.mjs'), 'local', '--again', plugin], join(out, job.package, 'pack.log'), undefined, {NATIVE_FIRST: '1', MODEL_SOURCE: copy, MODEL_CARGO: join(ticket, 'fleet-model-cargo.sh'), FLEET_COMPONENTS: out})
  Object.assign(state.jobs[job.package], {packed: code === 0, packSeconds: Math.round((Date.now() - began) / 1000)})
  save()
  console.log(`${plugin}: ${code === 0 ? 'model packed' : `packing ended ${code}`} after ${state.jobs[job.package].packSeconds} s`)
}
state.ended = new Date().toISOString()
save()
console.log(`${built.length} of ${jobs.length} components built, source ${state.source}`)
process.exitCode = built.length === jobs.length ? 0 : 1
