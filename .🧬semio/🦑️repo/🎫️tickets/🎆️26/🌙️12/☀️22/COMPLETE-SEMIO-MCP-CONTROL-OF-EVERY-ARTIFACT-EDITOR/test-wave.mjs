// 🧫️ wave-schedule.mjs and the log classification with made-up builds: a stop is repeated once then moved to the end, and a link on a host that never has its peak free still runs: node test-wave.mjs
import assert from 'node:assert/strict'
import {runWave} from './wave-schedule.mjs'
import {gapTurns} from './wave-gateway.mjs'
import {classify} from './wave-run.mjs'
import {planLink, swapHolds, swapUsedMiB} from './link-plan.mjs'
import {existsSync, mkdirSync, mkdtempSync, rmSync, utimesSync, writeFileSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {join} from 'node:path'
import {profileOf, recompiled, removable, snapshotUnits, unitsOfProfiles} from './wave-units.mjs'

const play = async (order, script) => {
  const calls = [], lines = []
  const results = await runWave({order, note: text => lines.push(text), build: async ({plugin, remaining}) => {
    calls.push(plugin)
    const kind = script[plugin]?.shift() ?? 'ok'
    assert.ok(!remaining.includes(plugin))
    return {kind, detail: kind, fatal: kind === 'fatal'}
  }})
  return {calls, results, lines}
}
let run = await play(['a', 'b'], {a: ['stopped', 'ok']})
assert.deepEqual(run.calls, ['a', 'a', 'b'])
run = await play(['a', 'b'], {a: ['stopped', 'stopped', 'ok']})
assert.deepEqual(run.calls, ['a', 'a', 'b', 'a'])
assert.equal(run.results.a, 'ok')
run = await play(['a', 'b'], {a: ['stopped', 'stopped', 'stopped', 'stopped']})
assert.equal(run.results.a, 'stopped')
assert.match(run.lines.join('\n'), /retry at the end[\s\S]*ERROR stopped again/u)
run = await play(['a', 'b'], {a: ['error']})
assert.deepEqual(run.calls, ['a', 'b'])
run = await play(['a', 'b'], {a: ['fatal']})
assert.deepEqual(run.calls, ['a'])

// the host can never grant the peak: a heavy link reserves what it can, waits at most ten minutes for available memory and then runs, alone
const never = {peakMiB: 6144, spareMiB: 2600, availableMiB: 5000}
assert.deepEqual(planLink({...never, waitedMinutes: 0}), {action: 'wait', alone: true})
assert.deepEqual(planLink({...never, waitedMinutes: 10}), {action: 'link', alone: true, reserveMiB: 2600, threads: 6, anyway: true})
assert.equal(planLink({...never, spareMiB: -900, waitedMinutes: 10}).reserveMiB, 1536)
assert.equal(planLink({...never, spareMiB: 9000, waitedMinutes: 10}).reserveMiB, 3072)
assert.deepEqual(planLink({...never, availableMiB: 6500, waitedMinutes: 0}), {action: 'link', alone: true, reserveMiB: 2600, threads: 6, anyway: false})
assert.deepEqual(planLink({peakMiB: 3072, spareMiB: 2000, availableMiB: 4000, waitedMinutes: 0}), {action: 'link', alone: false, reserveMiB: 2000, threads: 6, anyway: false})
// the heavy block waits for the swap, at most ten minutes
assert.equal(swapUsedMiB('vm.swapusage: total = 8192.00M  used = 6976.44M  free = 1215.56M  (encrypted)'), 6976.44)
assert.ok(swapHolds({usedMiB: 6977, waitedMinutes: 0}))
assert.ok(!swapHolds({usedMiB: 6977, waitedMinutes: 10}) && !swapHolds({usedMiB: 6000, waitedMinutes: 0}))

const log = (...lines) => classify(lines.join('\n'), lines, 1, 1).kind
assert.equal(log('timing x', 'exit 0'), 'ok')
assert.equal(log('[warden] cancelled rustc pid 1 (5342 MB): memory', 'exit 1'), 'stopped')
assert.equal(log('process didn\'t exit successfully: rustc (signal: 9, SIGKILL: kill)', 'exit 1'), 'stopped')
assert.equal(log('error[E0277]: the trait bound is not satisfied', 'exit 1'), 'error')
assert.equal(classify('exit 0', ['exit 0'], 1, 0).kind, 'error')
// lean repeats stay before the boundary, heavy ones go to the very end
const events = []
await runWave({order: ['lean', '|', 'heavy'], note: () => {}, atBoundary: async () => events.push('boundary'), build: async ({plugin}) => {
  events.push(plugin)
  return {kind: plugin === 'lean' && events.filter(event => event === 'lean').length < 3 ? 'stopped' : 'ok', detail: ''}
}})
assert.deepEqual(events, ['lean', 'lean', 'lean', 'boundary', 'heavy'])

// after a plugin only its own component units go, never a host unit and never a shared one
const owned = new Set(['semio-s-artifact-x'])
const may = (platform, name) => removable({platform, componentPlatform: 'wasm32-wasip2', name, ownPackage: 'semio-hub-x-component', owned})
assert.ok(may('wasm32-wasip2', 'semio-s-artifact-x') && may('wasm32-wasip2', 'semio-hub-x-component'))
assert.ok(!may('.', 'semio-s-artifact-x') && !may('.', 'anyhow') && !may('wasm32-wasip2', 'anyhow'))

// a unit whose compile was started again is found, a new one and one of the plugin's own are not
const base = mkdtempSync(join(tmpdir(), 'units-'))
const put = (unit, time) => { const folder = join(base, unit, 'fingerprint'); mkdirSync(folder, {recursive: true}); writeFileSync(join(folder, 'invoked.timestamp'), ''); utimesSync(join(folder, 'invoked.timestamp'), time, time) }
put('wasm32-wasip2/prototype/build/serde/1', 1000); put('prototype/build/anyhow/2', 1000)
const before = snapshotUnits(base, ['wasm32-wasip2', '.'], 'prototype')
put('prototype/build/anyhow/2', 2000); put('wasm32-wasip2/prototype/build/serde/3', 2000)
assert.deepEqual(recompiled(before, snapshotUnits(base, ['wasm32-wasip2', '.'], 'prototype')), ['./anyhow/2'])
assert.deepEqual(recompiled(before, snapshotUnits(base, ['wasm32-wasip2', '.'], 'prototype'), new Set(['anyhow'])), [])
// at the boundary only component units of a lean profile go: no host unit, no other profile
const fingerprint = (unit, profile) => { put(unit, 1000); writeFileSync(join(base, unit.replace('/prototype/build/', '/prototype/build/'), 'fingerprint', 'lib.json'), `{"rustc":1,"profile":${profile},"path":2}`) }
fingerprint('wasm32-wasip2/prototype/build/lean-unit/1', '15333052838518479273')
fingerprint('wasm32-wasip2/prototype/build/thin-unit/1', '1445619587426614800')
fingerprint('prototype/build/host-unit/1', '15333052838518479273')
const lean = new Set([profileOf(base, 'prototype', 'wasm32-wasip2/lean-unit/1')])
assert.deepEqual(unitsOfProfiles(base, 'prototype', 'wasm32-wasip2', lean, true), ['wasm32-wasip2/lean-unit/1'])
assert.ok(!existsSync(join(base, 'wasm32-wasip2/prototype/build/lean-unit/1')) && existsSync(join(base, 'wasm32-wasip2/prototype/build/thin-unit/1')) && existsSync(join(base, 'prototype/build/host-unit/1')))
rmSync(base, {recursive: true, force: true})
// gateway and check requests run in the gaps, at most one per gap and alternating, gateways at most after every third package, in the order of their numbers
const requests = mkdtempSync(join(tmpdir(), 'gaps-')), clone = join(requests, 'clone')
mkdirSync(join(clone, '🧰️framework'), {recursive: true})
const ran = [], notes = []
const turn = gapTurns({folder: requests, note: text => notes.push(text), freeGiB: () => 20, room: 15, build: async name => { ran.push(name); if (name === '2-b') throw Error('link failed'); return 'ok' }, check: async (name, request) => { ran.push(`${name}:${request.minutes}`); return 'ok' }})
const ask = (kind, name, text) => { mkdirSync(join(requests, kind), {recursive: true}); writeFileSync(join(requests, kind, name), text) }
await turn()
for (const name of ['10-c', '1-a', '2-b']) ask('gateway-request', name, `${clone}\n`)
const wanted = extra => JSON.stringify({source: clone, action: 'test', packages: ['semio-x'], ...extra})
ask('check-request', '3-store.json', wanted({minutes: 90}))
ask('check-request', '4-perf.json', wanted({minutes: 2}))
ask('check-request', '5-bad.json', wanted({filter: 'x; rm -rf /'}))
ask('check-request', '6-bad.json', JSON.stringify({source: '/nowhere', action: 'check', packages: ['a']}))
for (let at = 0; at < 8; at++) { ran.push('|'); await turn() }
assert.equal(ran.join(' '), '| 1-a | 3-store.json:10 | 4-perf.json:2 | 2-b | | | 10-c |')
assert.ok(notes.some(line => line.includes('link failed')))
assert.ok(notes.some(line => line.includes('5-bad.json: ERROR the filter')) && notes.some(line => line.includes('6-bad.json: ERROR no source clone')))
rmSync(requests, {recursive: true, force: true})
// checks wait until they may start, gateways do not
const gated = mkdtempSync(join(tmpdir(), 'gated-')), tree = join(gated, 'clone'), seen = []
mkdirSync(join(tree, '🧰️framework'), {recursive: true})
let open = false
const hold = gapTurns({folder: gated, note: text => seen.push(text), freeGiB: () => 18, room: 15, checksMayStart: () => open, build: async () => 'built', check: async () => 'checked'})
for (const [kind, name, text] of [['gateway-request', '1-g', tree], ['check-request', '2-c.json', JSON.stringify({source: tree, action: 'check', packages: ['a']})]]) { mkdirSync(join(gated, kind), {recursive: true}); writeFileSync(join(gated, kind, name), text) }
await hold(); await hold(); await hold()
assert.equal(seen.filter(line => line.includes('waits for')).length, 1)
assert.ok(seen.some(line => line === 'gateway 1-g: built') && !seen.some(line => line.endsWith('checked')))
open = true
await hold()
assert.ok(seen.some(line => line === 'check 2-c.json: checked'))
rmSync(gated, {recursive: true, force: true})
console.log('PASS: wave schedule')
