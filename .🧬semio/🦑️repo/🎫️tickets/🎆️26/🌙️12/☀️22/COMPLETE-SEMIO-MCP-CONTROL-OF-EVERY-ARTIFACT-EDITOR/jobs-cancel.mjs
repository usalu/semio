// 🛑️ What a history verb cancelled at several moments leaves behind on the note model: the gateway's own answer
// (notifications/cancelled sent beside the call, which the SDK would otherwise discard), the blocks and history before and
// after, one further edit, and the same once more from a freshly started gateway. Arguments: as jobs-live.mjs, then delays in ms.
import {mkdirSync, rmSync, readFileSync} from 'node:fs'
import {openSemio} from './mcp-client.mjs'
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync(process.argv[3], 'utf8')
const folder = process.argv[2]; rmSync(folder, {recursive: true, force: true}); mkdirSync(folder, {recursive: true})
const open = () => openSemio(folder, folder + '/log.txt', {gateway: process.argv[5], catalog: process.argv[4], startupMs: 60000})
let s = await open()
const call = async (name, args) => { const started = Date.now(); let r; try { r = await s.client.callTool({name, arguments: args}, undefined, {timeout: 600000}) } catch (error) { r = {isError: true, content: String(error.message ?? error)} } return {seconds: ((Date.now() - started) / 1000).toFixed(1), error: r.isError ? (r.structuredContent ?? r.content) : undefined, body: r.structuredContent} }
let artifactRef
const blocks = async () => [...((await call('artifact_state', {artifactRef, facets: ['document']})).body?.untrusted?.content?.facets?.document?.value?.dsl ?? '?').matchAll(/^\s+\w+ id=(\S+)/gmu)].map(match => match[1].slice(-6)).sort().join(' ')
const history = async () => { const {body} = await call('history_get', {artifactRef}); return {revision: body.revision, line: `cursor ${body.cursor} canRedo ${body.canRedo} applied [${(body.untrusted?.content?.entries ?? []).filter(entry => entry.editId).map(entry => `${entry.entrySeq}:${entry.applied !== false ? 'on' : 'off'}`).join(' ')}]`} }
const add = async y => { const p = (await call('action_prepare', {capabilityId: 'note.s.note.note@1/*#editor.cmd.addBlock', target: {artifactRef, pluginId: 'note', appId: 's.note.note@1/*#editor'}, input: {kind: 'text', x: 10, y}})).body; const done = await call('action_invoke', {preparedActionHandle: p?.preparedHandle, expectedRevision: p?.expectedRevision}); return done.error ? 'REFUSED ' + JSON.stringify(done.error).slice(0, 200) : `ok after ${done.seconds}s` }
for (const delay of process.argv.slice(6).map(Number)) {
  artifactRef = `c${delay}`
  await call('artifact_create', {artifactId: artifactRef, kind: 's.note.note@1/*#editor'}); await add(20); await add(60)
  const before = await blocks(), head = await history()
  const id = s.client._requestMessageId
  const timer = setTimeout(() => s.client.notification({method: 'notifications/cancelled', params: {requestId: id, reason: 'probe'}}), delay)
  const answer = await call('history_apply', {artifactRef, verb: 'undo', expectedRevision: head.revision}); clearTimeout(timer)
  const state = await call('history_get', {artifactRef})
  const after = await blocks(), then = await history()
  console.log(`\ncancel at ${delay}ms: answered after ${answer.seconds}s`, answer.error ? 'ERR ' + JSON.stringify(answer.error).slice(0, 300) : `changed=${answer.body?.changed}`)
  console.log('  before', before, '|', head.line)
  console.log('  after ', after, '|', then.line, `(first read after it ${state.seconds}s)`)
  console.log('  next edit', await add(100), '->', await blocks(), '|', (await history()).line)
  const live = await blocks(); await s.close(); s = await open()
  console.log('  reopened by a new gateway', await blocks() === live ? 'the same blocks' : 'DIFFERENT: ' + await blocks())
}
await s.close()
