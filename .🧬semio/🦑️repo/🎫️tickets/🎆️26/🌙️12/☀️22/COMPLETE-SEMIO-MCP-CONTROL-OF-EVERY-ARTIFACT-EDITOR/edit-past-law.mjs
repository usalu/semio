// 📜️ Law, live: a past edit committed from the guest survives the gateway's save and a reopen, and the log keeps every old edit.
// Adds three blocks to a note, withdraws the FIRST (so a middle and the last edit are both replayed: the refusal needs a
// change in the last stored record, which forces a full print, and one in an older record that print then carries), commits
// the result as a new alternative, restarts the gateway on the same folder and reads again. Needs the history-edit route
// fix and the `sessions` part. The overwrite choice needs a human approval and is not run here.
// node edit-past-law.mjs <gateway> <model location> <catalog>
import {readFileSync, rmSync, mkdirSync} from 'node:fs'
import {join} from 'node:path'
import {openSemio} from './mcp-client.mjs'

const [gateway, model, catalog] = process.argv.slice(2)
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync(model, 'utf8')
const folder = join(import.meta.dirname, '🗑️generated', 'edit-past-law')
rmSync(folder, {recursive: true, force: true})
mkdirSync(folder, {recursive: true})
const artifactRef = 'law-1'
const open = async () => {
  const semio = await openSemio(folder, join(folder, 'server.log'), {gateway, catalog})
  const call = async (name, args) => (await semio.client.callTool({name, arguments: args}, undefined, {timeout: 900000})).structuredContent
  return {semio, call}
}
const check = (label, holds, detail) => {
  console.log(holds ? 'ok ' : 'ERR', label, holds ? '' : JSON.stringify(detail).slice(0, 600))
  if (!holds) process.exitCode = 1
}
const invoke = async (call, capabilityId, input) => {
  const prepared = await call('action_prepare', {capabilityId, target: {artifactRef}, input})
  if (!prepared.preparedHandle) return prepared
  return call('action_invoke', {preparedActionHandle: prepared.preparedHandle})
}
const history = async call => (await call('history_get', {artifactRef})).untrusted?.content
const blocks = async call => (await call('artifact_state', {artifactRef, facets: ['document']})).untrusted?.content?.facets?.document?.value?.json?.blocks ?? []
const editIds = read => (read?.entries ?? []).map(entry => entry.editId).filter(Boolean)

let {semio, call} = await open()
await call('artifact_create', {artifactId: artifactRef, kind: 's.note.note@1/*#editor'})
for (const n of [1, 2, 3]) check(`add block ${n}`, !(await invoke(call, 'note.s.note.note@1/*#editor.cmd.addBlock', {kind: 'text'})).code, null)
await call('view_get', {artifactRef, locale: 'en', facets: ['view']})
const before = await history(call)
const kept = editIds(before)
const first = before?.entries?.filter(entry => entry.editId && entry.mutations?.length).at(-1)
check('the first edit lists its operation', Boolean(first), before)
for (const [verb, input] of [['historyEditBegin', {mutationId: first?.mutations[0].mutationId}], ['historyEditWithdraw', {}], ['historyEditAccept', {}], ['historyEditFinalize', {}], ['historyEditCommit', {name: 'Without the first block'}]]) {
  const answer = await invoke(call, `framework.${verb}`, input)
  check(verb, !answer.code, answer)
}
const open2 = (await call('view_get', {artifactRef, locale: 'en', facets: ['sessions']})).untrusted?.content?.sessions?.value
check('no session stays open', open2?.historyEdit === null, open2)
check('two blocks after the commit', (await blocks(call)).length === 2, await blocks(call))
await semio.close()

;({semio, call} = await open())
await call('artifact_open', {artifactId: artifactRef})
check('two blocks after a reopen', (await blocks(call)).length === 2, await blocks(call))
const after = editIds(await history(call))
check('every old edit is still in the log', kept.every(id => after.includes(id)), {kept, after})
await semio.close()
process.exit(process.exitCode ?? 0)
