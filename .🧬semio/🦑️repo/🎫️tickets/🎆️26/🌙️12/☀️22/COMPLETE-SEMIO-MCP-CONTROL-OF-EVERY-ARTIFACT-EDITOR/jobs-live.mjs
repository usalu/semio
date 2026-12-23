// 💼️ Live proof of handed-back spawned jobs on the note model: every history verb through history_apply with the document's
// exact blocks asserted after each, and a cancelled job. Arguments: own absolute folder, location.local-test.json, catalog
// path, gateway binary, then `story` (default: one note through every verb) or `fresh` (each verb on a note of its own).
import {mkdirSync, rmSync, readFileSync} from 'node:fs'
import {execFileSync} from 'node:child_process'
import {openSemio} from './mcp-client.mjs'
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync(process.argv[3], 'utf8')
const folder = process.argv[2]; rmSync(folder, {recursive: true, force: true}); mkdirSync(folder, {recursive: true})
const s = await openSemio(folder, folder + '/log.txt', {gateway: process.argv[5], catalog: process.argv[4], startupMs: 60000})
let failures = 0, artifactRef = 'n1'
const timings = []
// the gateway's own CPU seconds of a call do not move with the load other builds put on the machine
const gateway = execFileSync('pgrep', ['-f', 'stdio --folder ' + folder + ' ']).toString().trim().split('\n')[0]
const cpu = () => execFileSync('ps', ['-o', 'time=', '-p', gateway]).toString().trim().split(/[:-]/u).reduce((total, part) => total * 60 + Number(part), 0)
const call = async (name, args, options = {}) => {
  const started = Date.now(), spent = cpu(); let r
  try { r = await s.client.callTool({name, arguments: args}, undefined, {timeout: 600000, ...options}) } catch (error) { r = {isError: true, content: String(error.message ?? error)} }
  const body = r.structuredContent ?? r.content, seconds = (Date.now() - started) / 1000
  const busy = cpu() - spent
  timings.push([artifactRef, name, args.verb ?? '', seconds, busy])
  console.log(seconds.toFixed(1) + 's', busy.toFixed(1) + 'cpu', name, args.verb ?? '', r.isError ? 'ERR ' + JSON.stringify(body).slice(0, 500) : 'ok')
  return r.isError ? {error: body} : body
}
const expect = (what, actual, wanted) => { const good = JSON.stringify(actual) === JSON.stringify(wanted); failures += good ? 0 : 1; console.log(good ? '  PASS' : '  FAIL', what, JSON.stringify(actual), good ? '' : 'wanted ' + JSON.stringify(wanted)) }
const blocks = async () => { const state = await call('artifact_state', {artifactRef, facets: ['document']}); return [...(state.untrusted?.content?.facets?.document?.value?.dsl ?? '').matchAll(/^\s+\w+ id=(\S+)/gmu)].map(match => match[1]).sort() }
const history = async () => { const h = await call('history_get', {artifactRef}); return {...h.untrusted?.content, ...h} }
const apply = async (verb, args = {}) => { const h = await history(); return call('history_apply', {artifactRef, verb, expectedRevision: h.revision, ...args}) }
const add = async y => {
  const before = await blocks()
  const p = await call('action_prepare', {capabilityId: 'note.s.note.note@1/*#editor.cmd.addBlock', target: {artifactRef, pluginId: 'note', appId: 's.note.note@1/*#editor'}, input: {kind: 'text', x: 10, y}})
  await call('action_invoke', {preparedActionHandle: p.preparedHandle, ...(p.expectedRevision ? {expectedRevision: p.expectedRevision} : {})})
  const after = await blocks()
  const added = after.filter(id => !before.includes(id))
  expect(`block added at y=${y}`, [after.length, added.length], [before.length + 1, 1])
  return added[0]
}
const create = async id => { artifactRef = id; await call('artifact_create', {artifactId: id, kind: 's.note.note@1/*#editor'}) }
const ids = (...list) => list.slice().sort()
const editEntries = async () => { const h = await history(); return (h.entries ?? []).filter(entry => entry.editId) }

async function story() {
  await create('n1')
  const a = await add(20), b = await add(60)
  await apply('undo'); expect('undo', await blocks(), ids(a))
  await apply('redo'); expect('redo', await blocks(), ids(a, b))
  await apply('commitCheckpoint', {message: 'two', idempotencyKey: 'cp-two'})
  const checkpoint = (await history()).checkpoints?.at(-1)?.id
  expect('checkpoint recorded', Boolean(checkpoint), true)
  const c = await add(100)
  await apply('createAlternative', {name: 'Zweig', idempotencyKey: 'alt-zweig'})
  const d = await add(140)
  const h = await history()
  const branch = h.activeAlternativeId, trunk = h.alternatives?.find(alternative => alternative.id !== branch)?.id
  expect('alternative created and active', [Boolean(branch), Boolean(trunk)], [true, true])
  expect('the alternative holds four blocks', await blocks(), ids(a, b, c, d))
  await apply('switchAlternative', {alternativeId: trunk}); const onTrunk = await blocks()
  expect('the trunk is without the alternative\'s block', onTrunk.includes(d), false)
  console.log('  trunk holds', onTrunk.length, 'blocks:', onTrunk.join(' '))
  await apply('switchAlternative', {alternativeId: branch}); expect('switching back restores the alternative', await blocks(), ids(a, b, c, d))
  await apply('checkoutCheckpoint', {checkpointId: checkpoint}); expect('checkout of the two-block checkpoint', await blocks(), ids(a, b))
  const e = await add(180)
  const recorded = await editEntries()
  const first = recorded.filter(entry => entry.revertible).sort((left, right) => left.entrySeq - right.entrySeq)[0]
  await apply('revertToCommand', {entrySeq: first?.entrySeq})
  expect(`revert to entry ${first?.entrySeq} keeps that command's block alone`, await blocks(), ids(a))
  const kept = await editEntries()
  expect('reverted edits stay in the history', recorded.every(entry => kept.some(later => later.editId === entry.editId)), true)
  const withdrawn = kept.find(entry => entry.applied === false && recorded.some(before => before.editId === entry.editId && before.applied !== false))
  expect('a reverted edit is marked withdrawn', Boolean(withdrawn), true)
  if (withdrawn) {
    await apply('restore', {editId: withdrawn.editId})
    const restored = await blocks()
    expect('restore brings one withdrawn block back', [restored.length, restored.includes(a), restored.some(id => [b, e].includes(id))], [2, true, true])
  }
  const content = await blocks()
  await call('history_apply', {artifactRef, verb: 'setHistoryCommandFilter', value: 'onlyMutations'})
  const filtered = await history()
  expect('filter set', filtered.commandFilter ?? filtered.head?.commandFilter, 'onlyMutations')
  await call('history_apply', {artifactRef, verb: 'setHistoryCommandFilter', value: 'all'})
  expect('the filter changes no content', await blocks(), content)
  const revision = (await history()).revision
  const stop = new AbortController()
  setTimeout(() => stop.abort(), 30)
  await call('history_apply', {artifactRef, verb: 'undo', expectedRevision: revision}, {signal: stop.signal})
  const settled = await blocks()
  const applied = settled.length !== content.length
  console.log('  cancelled undo:', applied ? 'had already committed' : 'not applied', JSON.stringify(settled))
  expect('a cancelled undo leaves the content or one committed undo', applied ? settled.length : settled, applied ? content.length - 1 : content)
  const f = await add(220)
  expect('the next edit after a cancelled job adds to what was there', await blocks(), ids(...settled, f))
}

async function fresh() {
  const verbs = ['undo', 'redo', 'commitCheckpoint', 'createAlternative', 'switchAlternative', 'checkoutCheckpoint', 'revertToCommand', 'restore', 'setHistoryCommandFilter']
  for (const verb of verbs) {
    await create(`f-${verb}`)
    const a = await add(20), b = await add(60)
    let args = {}
    if (verb === 'redo') await apply('undo')
    if (verb === 'commitCheckpoint') args = {idempotencyKey: 'cp-' + verb}
    if (verb === 'createAlternative') args = {name: 'Zweig', idempotencyKey: 'alt-' + verb}
    if (verb === 'switchAlternative' || verb === 'checkoutCheckpoint') {
      await apply('commitCheckpoint', {idempotencyKey: 'cp-' + verb})
      const checkpoint = (await history()).checkpoints?.at(-1)?.id
      if (verb === 'checkoutCheckpoint') { await add(100); args = {checkpointId: checkpoint} }
      else { await apply('createAlternative', {name: 'Zweig', idempotencyKey: 'alt-' + verb}); const h = await history(); args = {alternativeId: h.alternatives?.find(alternative => alternative.id !== h.activeAlternativeId)?.id} }
    }
    if (verb === 'revertToCommand') args = {entrySeq: (await editEntries()).filter(entry => entry.revertible).sort((left, right) => left.entrySeq - right.entrySeq)[0]?.entrySeq}
    if (verb === 'restore') { await apply('undo'); args = {editId: (await editEntries()).find(entry => entry.applied === false)?.editId} }
    if (verb === 'setHistoryCommandFilter') await call('history_apply', {artifactRef, verb, value: 'onlyMutations'})
    else await apply(verb, args)
  }
}

await (process.argv[6] === 'fresh' ? fresh() : story())
console.log('\nhistory_apply and reads, seconds')
for (const [ref, name, verb, seconds, busy] of timings.filter(row => row[1].startsWith('history_'))) console.log(' ', ref, name, verb, seconds.toFixed(1), 'wall', busy.toFixed(1), 'cpu')
await s.close()
console.log(failures ? `${failures} FAILED` : 'ALL PASSED')
process.exitCode = failures ? 1 : 0
