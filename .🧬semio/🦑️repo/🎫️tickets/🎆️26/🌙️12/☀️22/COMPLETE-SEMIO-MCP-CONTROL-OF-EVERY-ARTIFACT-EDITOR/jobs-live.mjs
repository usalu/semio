// 💼️ Live proof of handed-back spawned jobs on the note model: every history verb through history_apply, a cancelled job, and the document after each. Arguments: own absolute folder, location.local-test.json, catalog path, gateway binary.
import {mkdirSync, rmSync, readFileSync} from 'node:fs'
import {openSemio} from './mcp-client.mjs'
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync(process.argv[3], 'utf8')
const folder = process.argv[2]; rmSync(folder, {recursive: true, force: true}); mkdirSync(folder, {recursive: true})
const s = await openSemio(folder, folder + '/log.txt', {gateway: process.argv[5], catalog: process.argv[4], startupMs: 60000})
let failures = 0
const call = async (name, args, options = {}) => {
  const started = Date.now(); let r
  try { r = await s.client.callTool({name, arguments: args}, undefined, {timeout: 200000, ...options}) } catch (error) { r = {isError: true, content: String(error.message ?? error)} }
  const body = r.structuredContent ?? r.content
  console.log(((Date.now() - started) / 1000).toFixed(1) + 's', name, args.verb ?? '', r.isError ? 'ERR ' + JSON.stringify(body).slice(0, 400) : 'ok')
  return r.isError ? {error: body} : body
}
const expect = (what, actual, wanted) => { const good = JSON.stringify(actual) === JSON.stringify(wanted); failures += good ? 0 : 1; console.log(good ? '  PASS' : '  FAIL', what, JSON.stringify(actual), good ? '' : 'wanted ' + JSON.stringify(wanted)) }
const artifactRef = 'n1'
const blocks = async () => { const state = await call('artifact_state', {artifactRef, facets: ['document']}); return (state.untrusted?.content?.facets?.document?.value?.dsl ?? '').split('\n').filter(line => /^\s+\w+ id=/.test(line)).length }
const history = async () => { const h = await call('history_get', {artifactRef}); return {...h.untrusted?.content, ...h} }
const apply = async (verb, args = {}) => { const h = await history(); return call('history_apply', {artifactRef, verb, expectedRevision: h.revision, ...args}) }
const add = async y => { const p = await call('action_prepare', {capabilityId: 'note.s.note.note@1/*#editor.cmd.addBlock', target: {artifactRef, pluginId: 'note', appId: 's.note.note@1/*#editor'}, input: {kind: 'text', x: 10, y}}); return call('action_invoke', {preparedActionHandle: p.preparedHandle, ...(p.expectedRevision ? {expectedRevision: p.expectedRevision} : {})}) }
await call('artifact_create', {artifactId: artifactRef, kind: 's.note.note@1/*#editor'})
await add(20); await add(60)
expect('two blocks added', await blocks(), 2)
await apply('undo'); expect('undo', await blocks(), 1)
await apply('redo'); expect('redo', await blocks(), 2)
await apply('commitCheckpoint', {message: 'two', idempotencyKey: 'cp-two'})
let h = await history()
const checkpoint = h.checkpoints?.at(-1)?.id
expect('checkpoint recorded', Boolean(checkpoint), true)
await add(100)
await apply('createAlternative', {name: 'Zweig', idempotencyKey: 'alt-zweig'})
await add(140)
h = await history()
const branch = h.activeAlternativeId, other = h.alternatives?.find(alternative => alternative.id !== branch)?.id
expect('alternative created and active', [Boolean(branch), Boolean(other)], [true, true])
const onBranch = await blocks()
await apply('switchAlternative', {alternativeId: other}); const onOther = await blocks()
await apply('switchAlternative', {alternativeId: branch}); expect('switching back restores the branch', await blocks(), onBranch)
console.log('  blocks on branch', onBranch, 'on the other alternative', onOther)
await apply('checkoutCheckpoint', {checkpointId: checkpoint}); expect('checkout of the two-block checkpoint', await blocks(), 2)
await add(180)
h = await history()
const first = h.entries?.filter(entry => entry.revertible).map(entry => entry.entrySeq).sort((a, b) => a - b)[0]
await apply('revertToCommand', {entrySeq: first}); console.log('  blocks after revert to entry', first, await blocks())
await call('history_apply', {artifactRef, verb: 'setHistoryCommandFilter', value: 'onlyMutations'})
expect('filter set', (await history()).commandFilter ?? (await history()).head?.commandFilter, 'onlyMutations')
await call('history_apply', {artifactRef, verb: 'setHistoryCommandFilter', value: 'all'})
const before = await blocks()
const revision = (await history()).revision
const stop = new AbortController()
setTimeout(() => stop.abort(), 30)
await call('history_apply', {artifactRef, verb: 'undo', expectedRevision: revision}, {signal: stop.signal})
await new Promise(resolve => setTimeout(resolve, 3000))
const after = await blocks()
console.log('  cancelled undo: blocks', before, '->', after, after === before ? '(not applied)' : '(had already committed)')
await add(220); expect('the guest serves the next edit after a cancelled job', await blocks(), after + 1)
await s.close()
console.log(failures ? `${failures} FAILED` : 'ALL PASSED')
process.exitCode = failures ? 1 : 0
