// 🏃️ The loop of model-wave.sh: one editors-queue.sh turn per package in the order of wave-schedule.mjs, one line per event in wave-status.txt: node wave-run.mjs <source> <stamp> <plugin …>
import {spawn, spawnSync} from 'node:child_process'
import {appendFileSync, closeSync, existsSync, openSync, readFileSync, readdirSync, rmSync, statSync, statfsSync} from 'node:fs'
import {join} from 'node:path'
import {runWave} from './wave-schedule.mjs'
import {checkLimits, gapTurns} from './wave-gateway.mjs'
import {sourceStampV1} from './source-stamp.mjs'
import {linkLimits, swapHolds, swapUsedMiB} from './link-plan.mjs'
import {profileOf, recompiled, snapshotUnits, unitsOfProfiles} from './wave-units.mjs'

const ticket = import.meta.dirname, root = join(ticket, '../../../../../../..')
const [source, kept, ...order] = process.argv.slice(2)
const editors = join(ticket, '🗑️generated', 'editors'), status = join(editors, 'wave-status.txt')
const note = text => appendFileSync(status, `${new Date().toTimeString().slice(0, 8)} ${text}\n`)
const memory = JSON.parse(readFileSync(join(ticket, 'link-memory.json'), 'utf8'))
const sizeOf = (folder, name) => {
  if (!existsSync(folder)) return 0
  return readdirSync(folder, {withFileTypes: true}).reduce((sum, entry) => sum + (entry.isDirectory() ? sizeOf(join(folder, entry.name), name) : entry.name === name ? statSync(join(folder, entry.name)).size : 0), 0)
}
const freeGiB = () => { const facts = statfsSync(root); return facts.bavail * facts.bsize / 2 ** 30 }
const sleep = ms => new Promise(done => setTimeout(done, ms))
const room = Number(process.env.MODEL_ROOM_GIB ?? 15)
const closures = (() => { try { return JSON.parse(readFileSync(join(ticket, '🗑️generated', 'H', 'closures.json'), 'utf8')).plugins } catch { return {} } })()
const packagesOf = plugin => new Set((closures[plugin]?.keys ?? []).map(key => key.slice(0, key.indexOf(' '))))
/** The packages only this plugin compiles. */
const ownedBy = plugin => { const others = new Set(Object.keys(closures).filter(id => id !== plugin).flatMap(id => [...packagesOf(id)])); return new Set([...packagesOf(plugin)].filter(name => !others.has(name))) }

// `<plugin>-lean` builds that plugin a second time, lean, into folders of its own, for the comparison of heavy and lean
const variantOf = item => item.endsWith('-lean') ? {plugin: item.slice(0, -5), lean: true, models: join(root, '.cache/native-mcp/local-models', item), env: {MODEL_LEAN: '1', MODEL_LOCAL: join(root, '.cache/native-mcp/local-models', item), MODEL_OUT: join(ticket, '🗑️generated', 'H-lean')}} : {plugin: item, lean: false, models: join(root, '.cache/native-mcp/local-models', item), env: {}}
const build0 = join(root, '.cache/native-mcp/models/b'), units = () => snapshotUnits(build0, ['wasm32-wasip2', '.'], 'prototype')
let builds = 0
// units older than the frozen source are out of date by themselves; WAVE_SINCE (ms) keeps the start of a wave that was started again
const since = Number(process.env.WAVE_SINCE ?? Date.now())
// the profile hashes the lean builds compiled with, and how the heavy packages link: decided once, at the boundary
const leanProfiles = new Set(), linkFile = join(editors, 'wave-link-profile')
let heavyLink, freed = false
/** 🔃️ The heavy block starts only when the swap has drained, or after ten minutes anyway. */
async function drainSwap() {
  if (process.platform !== 'darwin') return
  const used = () => swapUsedMiB(spawnSync('sysctl', ['vm.swapusage'], {encoding: 'utf8'}).stdout ?? ''), since = Date.now()
  for (let told = false; swapHolds({usedMiB: used(), waitedMinutes: (Date.now() - since) / 60000}); told = true) {
    if (!told) note(`before the heavy block: ${Math.round(used())} MB of swap in use, waiting up to ${linkLimits.waitMinutes} minutes for under ${linkLimits.swapMiB}`)
    await sleep(30000)
  }
  note(`heavy block starts with ${Math.round(used())} MB of swap in use`)
}
async function atBoundary() {
  await drainSwap()
  heavyLink = existsSync(linkFile) && readFileSync(linkFile, 'utf8').trim() === 'lean' ? 'lean' : 'thin'
  if (heavyLink === 'lean') return note('all lean packages are finished; the verdict is lean, so the heavy packages link lean too and the lean units stay. The heavy note model is left for its replacement after acceptance')
  if (!leanProfiles.size) return note('all lean packages are finished; no lean profile was seen compiling, so no unit is removed')
  const before = freeGiB(), gone = unitsOfProfiles(build0, 'prototype', 'wasm32-wasip2', leanProfiles, true)
  freed = gone.length > 0
  note(`all lean packages are finished, no verdict for lean: the heavy ones link thin; ${gone.length} lean component units removed (profile ${[...leanProfiles].join(' ')}), free ${before.toFixed(1)} -> ${freeGiB().toFixed(1)} GiB`)
}

async function build({plugin: item}) {
  // under the floor nothing starts: own units went when their plugin was packed, the lean units at the boundary; what is left is to wait
  // a package never waits because of the requested checks: their build folders go first
  if (freeGiB() < room) for (const folder of ['b/night', 't/night']) rmSync(join(root, '.cache/native-mcp', folder), {recursive: true, force: true})
  for (let told = false; freeGiB() < room; told = true) {
    if (!told) note(`${item} not started: ${freeGiB().toFixed(1)} GiB free, under ${room}; nothing more may be removed ${heavyLink ? 'after the boundary' : 'before the lean packages are finished'}`)
    await sleep(60000)
  }
  const now = sourceStampV1(source, join(root, '.cache/native-mcp/source-stamp-cache.json'))
  if (now !== kept) return {kind: 'error', fatal: true, detail: `STOPPED: the source changed, stamp ${kept} is now ${now}; nothing more is built`}
  const {plugin, lean, models, env} = variantOf(item)
  if (heavyLink === 'lean') env.MODEL_LEAN = '1'
  if (heavyLink === 'lean' && item === 'note') return {kind: 'ok', detail: 'not built: the lean note replaces the heavy one after its acceptance'}
  const round = lean ? 'wavelean' : 'wave', log = join(editors, `model-${plugin}-${round}.log`), started = Date.now(), before = units()
  spawnSync('sh', [join(ticket, 'editors-queue.sh'), round, `model:${plugin}`], {cwd: root, stdio: 'ignore', env: {...process.env, ...env, MODEL_STATUS: status, NATIVE_NEXT: '3', NATIVE_MEMORY: String(memory.firstRun)}})
  const text = existsSync(log) ? readFileSync(log, 'utf8') : '', lines = text.split('\n')
  const after = units(), again = recompiled(before, after, ownedBy(plugin), since)
  if (!heavyLink) for (const [unit, time] of after) if (unit.startsWith('wasm32-wasip2/') && before.get(unit) !== time) {
    const digits = profileOf(build0, 'prototype', unit)
    if (digits) leanProfiles.add(digits)
  }
  const component = sizeOf(models, '📦️component.wasm'), actor = sizeOf(models, '📦️actor.semio')
  const timing = new RegExp(`^timing ${plugin}: (.*)$`, 'mu').exec(text)?.[1]
  const facts = `${Math.round((Date.now() - started) / 1000)} s with the wait for the turn${timing ? `, ${timing}` : ''} | ${again.length} shared units compiled again | component ${Math.round(component / 1e6)} MB, actor ${Math.round(actor / 1e6)} MB | ${freeGiB().toFixed(1)} GiB free`
  const outcome = classify(text, lines, component, actor)
  const unit = `${plugin}${env.MODEL_LEAN ? ' (lean)' : ''}`
  // the proof before the wave runs on its own: the first two packages may add units but not compile an existing shared one again
  if (++builds <= 2 && again.length) return {kind: 'error', fatal: true, detail: `STOPPED: ${unit} compiled ${again.length} existing shared units again (${again.slice(0, 5).join(', ')}); ${facts}`}
  if (again.length) note(`${unit}: compiled again: ${again.slice(0, 5).join(', ')}`)
  return {...outcome, detail: `${outcome.detail}${outcome.detail ? ' | ' : ''}${env.MODEL_LEAN ? 'lean | ' : ''}${facts}`}
}

/** 🚪️ One gateway of a source clone with the live profile, in the queue's next turn, its link's peak memory measured. */
async function buildGateway(name, clone) {
  const out = join(root, '.cache/native-mcp', `gateway-${name}`), measured = join(editors, `gateway-${name}.time`), started = Date.now()
  rmSync(measured, {force: true})
  const run = spawnSync('sh', [join(ticket, 'live-gateway.sh')], {cwd: root, stdio: ['ignore', 'ignore', 'pipe'], maxBuffer: 1 << 28, env: {...process.env, NATIVE_FIRST: '1', NATIVE_NEXT: '3', NATIVE_MEMORY: '2600', NATIVE_SOURCE: clone, GATEWAY_OUT: out, NATIVE_WRAPPER: join(ticket, 'time-link.sh'), NATIVE_TIME_CRATE: 'semio_os_mcp', NATIVE_TIME_FILE: measured}})
  const facts = existsSync(measured) ? readFileSync(measured, 'utf8') : ''
  const peak = Number(/(\d+)\s+peak memory footprint/u.exec(facts)?.[1] ?? 0) / 2 ** 20
  const tail = `${Math.round((Date.now() - started) / 1000)} s${peak ? `, link peak ${Math.round(peak)} MB` : ''}`
  if (run.status === 0 && existsSync(out)) return `ok ${out} | ${tail}`
  return `ERROR ${String(run.stderr).split('\n').find(line => /^error/u.test(line))?.slice(0, 220) ?? `ended ${run.status ?? run.signal}`} | ${tail}`
}

/** 🧪️ One requested check or test in the queue's next turn, built in b/night; stopped at its time limit, counted from Cargo's first line, or when b/night passes its disk limit. */
async function runCheck(name, {source: tree, action, packages, manifest, filter, minutes}) {
  const builds = join(root, '.cache/native-mcp/b/night'), targets = join(root, '.cache/native-mcp/t/night'), log = join(editors, `check-${name}.log`), started = Date.now()
  const used = () => Number(spawnSync('du', ['-sck', builds, targets], {encoding: 'utf8'}).stdout.trim().split('\n').at(-1)?.split(/\s/u)[0] ?? 0) / 2 ** 20
  if (used() >= checkLimits.gibibytes) for (const folder of [builds, targets]) rmSync(folder, {recursive: true, force: true})
  const args = [join(ticket, 'native-cargo.sh'), action, '--offline', action === 'check' ? '--keep-going' : '--no-fail-fast', '--manifest-path', manifest, ...packages.flatMap(row => ['-p', row]), '--target-dir', targets, '--config', `build.build-dir=${JSON.stringify(builds)}`, ...(filter ? ['--', filter] : [])]
  const out = openSync(log, 'w')
  const child = spawn('sh', args, {cwd: root, detached: true, stdio: ['ignore', out, out], env: {...process.env, NATIVE_FIRST: '1', NATIVE_NEXT: '3', NATIVE_MEMORY: '2600', NATIVE_SOURCE: tree}})
  let working, stopped
  const watch = setInterval(() => {
    working ??= /^\s*(Compiling|Checking|Finished|Running)\b/mu.test(readFileSync(log, 'utf8')) ? Date.now() : undefined
    const size = used()
    stopped ??= size >= checkLimits.gibibytes ? `b/night passed ${checkLimits.gibibytes} GiB` : working && Date.now() - working > minutes * 60000 ? `its ${minutes} minutes are over` : Date.now() - started > 3600000 ? 'it got no turn and memory within an hour' : undefined
    if (stopped) try { process.kill(-child.pid, 'SIGTERM') } catch {}
  }, 15000)
  const code = await new Promise(done => child.on('exit', (status, signal) => done(status ?? signal)))
  clearInterval(watch)
  closeSync(out)
  return `${stopped ? `STOPPED, ${stopped}` : code === 0 ? 'ok' : `ERROR ended ${code}`} | ${Math.round((Date.now() - started) / 1000)} s, b/night ${used().toFixed(1)} GiB | log ${log}`
}

export function classify(text, lines, component, actor) {
  if (lines.filter(Boolean).at(-1)?.startsWith('exit 0') && component && actor) return {kind: 'ok', detail: ''}
  const reason = lines.find(line => /actor preparation requested|^error\[|emitter ended|does not verify|refused:|^STOP|could not compile(?!.*-component` \(lib\)\s*$)/u.test(line))
  const stopped = lines.find(line => /\[warden\] (cancelled|the build cannot finish)|signal: 9|SIGKILL|^error: stopped/u.test(line))
  if (stopped) return {kind: 'stopped', detail: stopped.slice(0, 220)}
  return {kind: 'error', detail: `${component && !actor ? 'no actor image; ' : ''}${(reason ?? lines.filter(Boolean).at(-2) ?? 'no log').slice(0, 220)}`}
}

if (process.argv[1] === import.meta.filename) {
  note(`wave of ${order.filter(item => item !== '|').length} packages from ${source}, stamp ${kept}: ${order.join(' ')}`)
  note('heavy links (thin LTO) peak ABOVE their reservation on this machine: they run alone, with 6 threads, and can still be stopped by the memory guard')
  const results = await runWave({order, build, note, atBoundary, between: gapTurns({folder: editors, note, freeGiB, room, build: buildGateway, check: runCheck, checksMayStart: () => freed || freeGiB() > 20})})
  const ok = Object.values(results).filter(kind => kind === 'ok').length
  note(`wave ended: ${ok} ok, ${Object.keys(results).length - ok} with errors, ${order.filter(item => item !== '|').length - Object.keys(results).length} not built`)
}
