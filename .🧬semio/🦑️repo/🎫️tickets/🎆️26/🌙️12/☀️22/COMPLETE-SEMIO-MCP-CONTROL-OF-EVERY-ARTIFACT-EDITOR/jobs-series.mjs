// 🔁️ Cancel series on the note model: `history_apply` undo is cancelled 0..200 ms after it was sent, five times each, and each
// time an edit and a read follow at once. Every acknowledged edit is kept in a model (a `changed=true` undo withdraws the newest
// applied one) and compared with what history_get calls applied, after each round and again from a new gateway.
// Arguments: as jobs-live.mjs, then optional delays in ms.
import {mkdirSync, rmSync, readFileSync} from 'node:fs'
import {openSemio} from './mcp-client.mjs'
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync(process.argv[3], 'utf8')
const folder = process.argv[2]; rmSync(folder, {recursive: true, force: true}); mkdirSync(folder, {recursive: true})
const open = () => openSemio(folder, folder + '/log.txt', {gateway: process.argv[5], catalog: process.argv[4], startupMs: 60000})
let s = await open(), failures = 0
const call = async (name, args) => { try { const r = await s.client.callTool({name, arguments: args}, undefined, {timeout: 600000}); return r.isError ? {error: r.structuredContent} : r.structuredContent } catch (error) { return {error: String(error.message ?? error)} } }
const delays = process.argv.slice(6).map(Number)
const notes = []
let artifactRef
const entries = async () => { const h = await call('history_get', {artifactRef}); if (h.error) return {error: h.error}; return {revision: h.revision, edits: (h.untrusted?.content?.entries ?? []).filter(entry => entry.editId)} }
const add = async y => { const p = await call('action_prepare', {capabilityId: 'note.s.note.note@1/*#editor.cmd.addBlock', target: {artifactRef, pluginId: 'note', appId: 's.note.note@1/*#editor'}, input: {kind: 'text', x: 10, y}}); if (p.error) return {error: p.error}; const done = await call('action_invoke', {preparedActionHandle: p.preparedHandle, expectedRevision: p.expectedRevision}); return done.status === 'SUCCEEDED' ? {id: done.revisionAfter.headEditId} : {error: done.error ?? done} }
const check = async (label, model) => {
  const now = await entries()
  if (now.error) { failures += 1; return console.log('  FAIL', label, 'history unreadable', JSON.stringify(now.error).slice(0, 300)) }
  const bad = [...model].filter(([id, applied]) => { const entry = now.edits.find(edit => edit.editId === id); return !entry || (entry.applied !== false) !== applied }).map(([id, applied]) => { const entry = now.edits.find(edit => edit.editId === id); return `${id} wanted ${applied ? 'applied' : 'withdrawn'} is ${entry ? (entry.applied !== false ? 'applied' : 'withdrawn') : 'MISSING'}` })
  if (bad.length) { failures += 1; console.log('  FAIL', label, bad.join('; ')) }
  return bad.length === 0
}
for (const delay of delays.length ? delays : [0, 5, 10, 20, 30, 50, 80, 120, 200]) {
  artifactRef = `d${delay}`
  const model = new Map(); notes.push([artifactRef, model])
  await call('artifact_create', {artifactId: artifactRef, kind: 's.note.note@1/*#editor'})
  const seed = await add(20); if (seed.id) model.set(seed.id, true)
  for (let round = 0; round < 5; round++) {
    const head = await entries()
    const request = s.client._requestMessageId
    const undo = call('history_apply', {artifactRef, verb: 'undo', expectedRevision: head.revision})
    await new Promise(done => setTimeout(done, delay))
    await s.client.notification({method: 'notifications/cancelled', params: {requestId: request, reason: 'series'}})
    const edit = add(60 + 40 * round)
    const [answer, added] = [await undo, await edit]
    const done = answer.changed === true
    if (done) { const newest = [...model].reverse().find(([, applied]) => applied); if (newest) model.set(newest[0], false) }
    if (added.id) model.set(added.id, true)
    console.log(`delay ${delay} round ${round}: undo ${done ? 'DONE' : answer.error ? (answer.error.code ?? String(answer.error)).slice(0, 80) : 'changed=' + answer.changed}, edit ${added.id ? added.id.slice(5, 11) + ' acknowledged' : 'REFUSED ' + JSON.stringify(added.error).slice(0, 200)}`)
    await check(`delay ${delay} round ${round}`, model)
  }
}
await s.close(); s = await open()
for (const [id, model] of notes) { artifactRef = id; if (await check(`new gateway, ${id}`, model)) console.log('  PASS new gateway', id, model.size, 'acknowledged edits as expected') }
await s.close()
console.log(failures ? `${failures} FAILED` : 'ALL PASSED')
