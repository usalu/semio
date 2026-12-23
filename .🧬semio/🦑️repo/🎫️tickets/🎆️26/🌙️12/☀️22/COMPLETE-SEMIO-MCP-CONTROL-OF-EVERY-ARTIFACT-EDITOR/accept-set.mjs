// ✅️ The whole live acceptance of one frozen set, with a table at the end: node accept-set.mjs <set folder> <out folder> [check …]
// The set folder holds `gateway`, `note/location.local-test.json` and `catalog/`. Without check names every check runs, each under its own time limit.
import {spawnSync} from 'node:child_process'
import {mkdirSync, rmSync, readFileSync, writeFileSync, readdirSync, statSync} from 'node:fs'
import {join, resolve} from 'node:path'
import {openSemio, repoRoot} from './mcp-client.mjs'

const [setArgument, outArgument, ...only] = process.argv.slice(2)
if (!setArgument || !outArgument) throw new Error('usage: node accept-set.mjs <set folder> <out folder> [check …]')
const set = resolve(setArgument), out = resolve(outArgument), ticket = import.meta.dirname
const gateway = join(set, 'gateway'), models = join(set, 'note/location.local-test.json'), catalog = join(set, 'catalog')
const appId = 's.note.note@1/*#editor', addBlock = 'note.s.note.note@1/*#editor.cmd.addBlock'
mkdirSync(out, {recursive: true})

const expect = (condition, detail) => { if (!condition) throw new Error(typeof detail === 'string' ? detail : JSON.stringify(detail).slice(0, 400)) }

async function session(name, location = models, fresh = true) {
  const folder = join(out, name)
  if (fresh) rmSync(folder, {recursive: true, force: true})
  mkdirSync(folder, {recursive: true})
  process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync(location, 'utf8')
  const semio = await openSemio(folder, join(folder, 'server.log'), {gateway, catalog, startupMs: 180000})
  const call = async (tool, args) => {
    const answer = await semio.client.callTool({name: tool, arguments: args}, undefined, {timeout: 200000})
    return {error: !!answer.isError, body: answer.structuredContent ?? answer.content}
  }
  const ok = async (tool, args) => { const answer = await call(tool, args); expect(!answer.error, `${tool}: ${JSON.stringify(answer.body).slice(0, 300)}`); return answer.body }
  const create = ref => ok('artifact_create', {artifactId: ref, kind: appId})
  const prepare = (ref, y) => ok('action_prepare', {capabilityId: addBlock, target: {artifactRef: ref, pluginId: 'note', appId}, input: {kind: 'text', x: 10, y}})
  const add = async (ref, y) => { const prepared = await prepare(ref, y); return ok('action_invoke', {preparedActionHandle: prepared.preparedHandle, ...(prepared.expectedRevision ? {expectedRevision: prepared.expectedRevision} : {})}) }
  const state = ref => ok('artifact_state', {artifactRef: ref, facets: ['document']})
  const document = async ref => (await state(ref)).untrusted.content.facets.document.value.dsl
  const history = ref => ok('history_get', {artifactRef: ref})
  const verb = async (ref, name, extra = {}) => ok('history_apply', {artifactRef: ref, verb: name, expectedRevision: (await history(ref)).revision, ...extra})
  return {folder, call, ok, create, prepare, add, state, document, history, verb, close: semio.close}
}

const shows = (dsl, y) => new RegExp(`^\\s*text id=\\S+ .*\\by=${y}\\b`, 'm').test(dsl)

const script = (file, args, env, seconds) => {
  const done = spawnSync(process.execPath, [join(ticket, file), ...args], {cwd: repoRoot, encoding: 'utf8', timeout: seconds * 1000, maxBuffer: 1 << 28, env: {...process.env, ...env}})
  writeFileSync(join(out, `${file.replaceAll('/', '-')}.txt`), `${done.stdout ?? ''}${done.stderr ?? ''}`)
  return done
}
const passed = (done, seconds) => { expect(done.signal === null, `over the limit of ${seconds} s`); expect(done.status === 0, `exit ${done.status}: ${(done.stdout ?? '').trim().split('\n').slice(-3).join(' | ')}`) }

// Every law `set-2-laws.json` names must show as passed in a log written after the set's gateway: one that did not run has failed.
const logs = folder => readdirSync(folder, {withFileTypes: true}).flatMap(entry => entry.isDirectory() ? (entry.name === 'ws' || entry.name === 'target' ? [] : logs(join(folder, entry.name))) : /\.(log|txt)$/.test(entry.name) ? [join(folder, entry.name)] : [])
const modelLaws = ['a_trap_in_the_background_head_read_loses_nothing', 'no_head_is_read_while_an_action_is_prepared', 'history_verbs_run_as_guest_jobs_on_a_real_document', 'an_edit_after_a_cancelled_call_works_at_every_cancel_point', 'every_end_of_a_command_leaves_the_channel_usable']

// One history scenario, then undo of everything and redo of everything, the document after every step; with `restart` the gateway is
// restarted between the scenario and the steps. Block ids differ between runs, so they are masked.
async function walk(name, scenario, restart) {
  let semio = await session(name)
  await semio.create('n1')
  await scenario(semio)
  if (restart) { await semio.close(); semio = await session(name, models, false) }
  try {
    const seen = async () => (await semio.document('n1')).replaceAll(/\bid=\S+/g, 'id=?')
    const steps = [await seen()]
    for (const [verb, open] of [['undo', 'canUndo'], ['redo', 'canRedo']]) {
      for (let count = 0; count < 8 && (await semio.history('n1'))[open]; count++) {
        const answer = await semio.verb('n1', verb)
        if (!answer.changed) break
        steps.push(`${verb}: ${await seen()}`)
      }
    }
    return steps
  } finally { await semio.close() }
}
const same = async (name, scenario) => {
  const kept = await walk(`${name}-kept`, scenario, false), reopened = await walk(`${name}-reopened`, scenario, true)
  const at = kept.findIndex((step, index) => step !== reopened[index])
  expect(at === -1 && kept.length === reopened.length, `after a restart step ${at === -1 ? kept.length : at} differs (${kept.length} and ${reopened.length} steps)`)
  return `${kept.length} steps agree`
}

const checks = {
  'undo and redo after a restart: a middle edit taken back': {seconds: 120, run: () => same('walk-middle', async semio => {
    await semio.add('n1', 20)
    const second = await semio.add('n1', 40)
    await semio.add('n1', 60)
    await semio.ok('history_undo', {undoToken: second.undoToken})
  })},
  'undo and redo after a restart: after a checkout': {seconds: 120, run: () => same('walk-checkout', async semio => {
    await semio.add('n1', 20)
    await semio.add('n1', 40)
    await semio.verb('n1', 'commitCheckpoint', {message: 'two', idempotencyKey: 'two'})
    const checkpointId = (await semio.history('n1')).untrusted.content.checkpoints.at(-1).id
    await semio.add('n1', 60)
    await semio.verb('n1', 'checkoutCheckpoint', {checkpointId})
  })},
  'undo and redo after a restart: after an alternative switch': {seconds: 120, run: () => same('walk-alternative', async semio => {
    await semio.add('n1', 20)
    await semio.verb('n1', 'createAlternative', {name: 'branch', idempotencyKey: 'branch'})
    await semio.add('n1', 40)
    const trunk = (await semio.history('n1')).untrusted.content.alternatives.find(row => row.trunk).id
    await semio.verb('n1', 'switchAlternative', {alternativeId: trunk})
  })},
  'a past edit survives the save and a reopen': {seconds: 120, run: async () => passed(script('edit-past-law.mjs', [gateway, models, catalog], {}, 120), 120)},
  'model laws with the real note guest': {seconds: 420, run: async () => {
    const done = spawnSync('python3', [join(ticket, 'model-laws.py'), models, ...modelLaws], {cwd: repoRoot, encoding: 'utf8', maxBuffer: 1 << 28, timeout: 420000, env: {...process.env, NATIVE_LAW_SECONDS: '240', SEMIO_END_ROUNDS: '5'}})
    writeFileSync(join(out, 'model-laws.txt'), `${done.stdout ?? ''}${done.stderr ?? ''}`)
    passed(done, 420)
  }},
  'create, edit, history, view': {seconds: 150, run: async () => {
    const done = script('🗑️generated/mcp/edit.mjs', [join(out, 'edit'), models, catalog, gateway], {}, 150)
    passed(done, 150)
    expect(!done.stdout.includes(' ERR '), done.stdout.split('\n').find(line => line.includes(' ERR ')))
  }},
  'model of another channel is typed': {seconds: 60, run: async () => {
    const semio = await session('old-model', join(repoRoot, '.cache/native-mcp/kept-models/note-26-old/location.local-test.json'))
    try {
      await semio.create('n1')
      const answer = await semio.call('action_prepare', {capabilityId: addBlock, target: {artifactRef: 'n1', pluginId: 'note', appId}, input: {kind: 'text', x: 10, y: 20}})
      expect(answer.error && answer.body.details?.faultCode === 'plugin.channel-mismatch', answer.body)
      expect(answer.body.details.guestChannelVersion < answer.body.details.hostChannelVersion, answer.body.details)
    } finally { await semio.close() }
  }},
  '7-edit note opens in under 10 s': {seconds: 90, run: async () => {
    let semio = await session('open')
    await semio.create('n1')
    for (let y = 20; y <= 140; y += 20) await semio.add('n1', y)
    await semio.close()
    semio = await session('open', models, false)
    try {
      const started = Date.now()
      await semio.prepare('n1', 160)
      const seconds = (Date.now() - started) / 1000
      expect(seconds < 10, `${seconds.toFixed(1)} s`)
      return `${seconds.toFixed(1)} s`
    } finally { await semio.close() }
  }},
  'edits after checkout, revert, alternative switch and restart': {seconds: 150, run: async () => {
    let semio = await session('branches')
    await semio.create('n1')
    await semio.add('n1', 20)
    await semio.verb('n1', 'commitCheckpoint', {message: 'one', idempotencyKey: 'one'})
    const checkpointId = (await semio.history('n1')).untrusted.content.checkpoints.at(-1).id
    await semio.add('n1', 40)
    const visible = async (y, after) => { await semio.add('n1', y); expect(shows(await semio.document('n1'), y), `the edit after ${after} is not visible`) }
    await semio.verb('n1', 'checkoutCheckpoint', {checkpointId})
    await visible(60, 'checkout')
    const entry = (await semio.history('n1')).untrusted.content.entries.find(row => row.applied && row.revertible)
    await semio.verb('n1', 'revertToCommand', {entrySeq: entry.entrySeq})
    await visible(80, 'revert')
    await semio.verb('n1', 'createAlternative', {name: 'branch', idempotencyKey: 'branch'})
    await visible(100, 'a new alternative')
    const trunk = (await semio.history('n1')).untrusted.content.alternatives.find(row => row.trunk).id
    await semio.verb('n1', 'switchAlternative', {alternativeId: trunk})
    await visible(120, 'switching the alternative')
    const before = await semio.document('n1')
    await semio.close()
    semio = await session('branches', models, false)
    try {
      expect(await semio.document('n1') === before, 'the document differs after a restart')
      await visible(140, 'a restart')
    } finally { await semio.close() }
  }},
  'refused action, then an edit in under 10 s without a reload': {seconds: 90, run: async () => {
    process.env.SEMIO_LOAD_TRACE = '1'
    const semio = await session('refusal')
    const loads = () => (readFileSync(join(semio.folder, 'server.log'), 'utf8').match(/\[load-trace\] poll \d+ at /g) ?? []).length
    try {
      await semio.create('n1')
      await semio.add('n1', 20)
      const refused = await semio.call('action_prepare', {capabilityId: addBlock.replace('addBlock', 'deleteBlock'), target: {artifactRef: 'n1', pluginId: 'note', appId}, input: {blockId: 'absent'}})
      expect(refused.error, 'the guest accepted deleting a block it does not have')
      const before = loads(), started = Date.now()
      await semio.add('n1', 40)
      const seconds = (Date.now() - started) / 1000
      expect(loads() === before, `${loads() - before} document load polls after the refusal`)
      expect(seconds < 10, `${seconds.toFixed(1)} s`)
      return `${seconds.toFixed(1)} s`
    } finally { delete process.env.SEMIO_LOAD_TRACE; await semio.close() }
  }},
  'app-scope view verb': {seconds: 60, run: async () => {
    const semio = await session('view')
    try {
      await semio.create('n1')
      const view = await semio.ok('view_get', {artifactRef: 'n1', verbQuery: 'setCamera'})
      const verb = JSON.stringify(view).match(/"verbId":"([^"]*setCamera)"/)?.[1]
      expect(verb, 'view_get lists no setCamera')
      await semio.ok('view_apply', {artifactRef: 'n1', verbId: verb, input: {x: 1, y: 2, zoom: 1.5}})
    } finally { await semio.close() }
  }},
  'content stamp after undo and redo': {seconds: 90, run: async () => {
    const semio = await session('stamp')
    try {
      await semio.create('n1')
      await semio.add('n1', 20)
      const one = {document: await semio.document('n1'), stamp: (await semio.state('n1')).contentStamp.contentSha256}
      await semio.add('n1', 40)
      const two = {document: await semio.document('n1'), stamp: (await semio.state('n1')).contentStamp.contentSha256}
      expect(one.stamp !== two.stamp, 'an edit keeps the content stamp')
      for (const [name, wanted, previous] of [['undo', one, two], ['redo', two, one]]) {
        await semio.verb('n1', name)
        const state = await semio.state('n1')
        expect(state.untrusted.content.facets.document.value.dsl === wanted.document, `${name} shows another document`)
        expect(state.contentStamp.contentSha256 !== previous.stamp, `${name} keeps the stamp of the content before it`)
        expect((await semio.history('n1')).contentStamp.contentSha256 === state.contentStamp.contentSha256, `history_get and artifact_state disagree after ${name}`)
      }
    } finally { await semio.close() }
  }},
  'runtime acceptance, short form': {seconds: 2760, run: async () => {
    const done = spawnSync('sh', [join(ticket, 'runtime-soak/acceptance.sh'), set, 'short'], {cwd: repoRoot, encoding: 'utf8', timeout: 2760000, maxBuffer: 1 << 26})
    writeFileSync(join(out, 'runtime-acceptance.txt'), `${done.stdout ?? ''}${done.stderr ?? ''}`)
    for (const line of (done.stdout ?? '').trim().split('\n')) console.log(line)
    passed(done, 2760)
    return (done.stdout ?? '').trim().split('\n').filter(line => /^(PASS|FAIL|TOO-SLOW|NOT-RUN|KILLED-BY-GUARD) /.test(line)).join(' | ')
  }},
}

checks['every promised law passed'] = {seconds: 30, run: async () => {
  const since = statSync(gateway).mtimeMs
  const written = [...logs(join(ticket, '🗑️generated')), ...logs(out)].filter(file => statSync(file).mtimeMs > since).map(file => readFileSync(file, 'utf8')).join('\n')
  const names = JSON.parse(readFileSync(join(ticket, 'set-2-laws.json'), 'utf8'))
  const missing = names.filter(name => !new RegExp(`^(test (\\S+::)?${name} \\.\\.\\. ok|law ${name}: ok)\\s*$`, 'm').test(written))
  expect(!missing.length, `${missing.length} of ${names.length} not passed: ${missing.join(' ')}`)
  return `${names.length} passed`
}}

const rows = []
for (const [name, {seconds, run}] of Object.entries(checks)) {
  if (only.length && !only.includes(name)) continue
  const started = Date.now()
  let result = 'ok', detail = ''
  try {
    detail = await Promise.race([run(), new Promise((_, fail) => setTimeout(() => fail(new Error(`over the limit of ${seconds} s`)), seconds * 1000).unref())]) ?? ''
  } catch (error) { result = 'FAIL'; detail = String(error.message ?? error).replaceAll('\n', ' ').slice(0, 300) }
  rows.push([result, name, `${((Date.now() - started) / 1000).toFixed(0)} s`, `${seconds} s`, detail])
  console.log(rows.at(-1).join(' | '))
}
const table = ['| Result | Check | Time | Limit | Detail |', '|---|---|---|---|---|', ...rows.map(row => `| ${row.join(' | ')} |`)].join('\n')
writeFileSync(join(out, 'acceptance.md'), `${table}\n`)
console.log(`\n${table}`)
process.exit(rows.every(row => row[0] === 'ok') && rows.length ? 0 : 1)
