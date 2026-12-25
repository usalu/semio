// ✂️ Cancel series of the acceptance run: prepare, invoke, undo and checkout cancelled N ms after sending, each followed at once by an edit and a read, then every
// acknowledged edit checked against the log and the applied list from a new gateway. node series.mjs <out folder> <models location json> <catalog> <gateway> [operations] [delays] [rounds]
import {mkdirSync, rmSync, readFileSync} from 'node:fs'
import {openSemio} from '../mcp-client.mjs'
import {missing} from './acked.mjs'
import {leaks} from './escrow.mjs'
import {roomy} from './memory.mjs'
let turns = 0

const [out, models, catalog, gateway, operations = 'prepare,invoke,undo,checkout', delays = '0,5,10,20,30,50,80,120,200,500,2000,5000', rounds = '5'] = process.argv.slice(2)
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync(models, 'utf8'); process.env.SEMIO_ESCROW_TRACE = '1'
rmSync(out, {recursive: true, force: true}); mkdirSync(out + '/space', {recursive: true})
const open = () => openSemio(out + '/space', out + '/server.log', {gateway, catalog, startupMs: 180000})
let semio = await open(), failures = 0
const call = async (name, args, signal) => {
  try { const answer = await semio.client.callTool({name, arguments: args}, undefined, {timeout: 600000, signal}); return answer.isError ? {error: JSON.stringify(answer.structuredContent ?? answer.content).slice(0, 220)} : answer.structuredContent }
  catch (error) { return {error: String(error.message ?? error).slice(0, 220)} }
}
const appId = 's.note.note@1/*#editor'
const prepare = (artifactRef, y, signal) => call('action_prepare', {capabilityId: 'note.s.note.note@1/*#editor.cmd.addBlock', target: {artifactRef, pluginId: 'note', appId}, input: {kind: 'text', x: 10, y}}, signal)
const invoke = async (notes, prepared, signal) => {
  const done = await call('action_invoke', {preparedActionHandle: prepared.preparedHandle, expectedRevision: prepared.expectedRevision}, signal)
  for (const condition of done.postconditions ?? []) if (condition.startsWith('edit:')) notes.acknowledged.set(condition.slice(5), !notes.pinned)
  return done
}
const add = async (notes, y) => { const prepared = await prepare(notes.ref, y); return prepared.error ? prepared : invoke(notes, prepared) }
const read = async ref => { const history = await call('history_get', {artifactRef: ref}); return history.error ? history : {history, edits: (history.untrusted?.content?.entries ?? []).filter(entry => entry.editId)} }
const verb = async (ref, name, extra, signal) => call('history_apply', {artifactRef: ref, verb: name, expectedRevision: (await call('history_get', {artifactRef: ref})).revision, ...extra}, signal)
const check = async (label, notes) => {
  const now = await read(notes.ref)
  if (now.error) { failures++; return console.log('  FAIL', label, 'history unreadable', now.error) }
  const bad = [...notes.acknowledged].flatMap(([id, applied]) => {
    const entry = now.edits.find(edit => edit.editId === id)
    if (!entry) return [`${id} MISSING`]
    return !notes.pinned && applied && entry.applied === false ? [`${id} acknowledged but not applied`] : []
  })
  if (bad.length) { failures++; console.log('  FAIL', label, bad.join('; ')) }
}
const after = milliseconds => { const controller = new AbortController(); setTimeout(() => controller.abort('series'), milliseconds); return controller.signal }
const all = []
for (const operation of operations.split(',')) {
  for (const delay of delays.split(',').map(Number)) {
    const notes = {ref: `${operation}-${delay}`, acknowledged: new Map(), pinned: false}
    all.push(notes)
    await call('artifact_create', {artifactId: notes.ref, kind: appId})
    await add(notes, 20)
    let checkpointId
    if (operation === 'checkout') {
      await verb(notes.ref, 'commitCheckpoint', {message: 'series'})
      checkpointId = (await call('history_get', {artifactRef: notes.ref})).untrusted?.content?.checkpoints?.at(-1)?.id
    }
    for (let round = 0; round < +rounds; round++) {
      if (++turns % 10 === 0) await roomy()
      const y = 60 + 40 * round, started = Date.now()
      let cancelled
      if (operation === 'prepare') cancelled = await prepare(notes.ref, y, after(delay))
      else if (operation === 'invoke') { const prepared = await prepare(notes.ref, y); cancelled = prepared.error ? prepared : await invoke(notes, prepared, after(delay)) }
      else if (operation === 'undo') { cancelled = await verb(notes.ref, 'undo', {}, after(delay)); if (cancelled.changed) { const newest = [...notes.acknowledged].reverse().find(([, applied]) => applied); if (newest) notes.acknowledged.set(newest[0], false) } }
      else { cancelled = await verb(notes.ref, 'checkoutCheckpoint', {checkpointId}, after(delay)); notes.pinned = true }
      if (operation === 'undo' && cancelled.error) { const now = await read(notes.ref); for (const [id] of notes.acknowledged) { const entry = now.edits?.find(edit => edit.editId === id); if (entry) notes.acknowledged.set(id, entry.applied !== false) } }
      const edit = await add(notes, y + 20)
      const refused = edit.error ? `REFUSED ${edit.error}` : 'acknowledged'
      if (edit.error) failures++
      console.log(`${operation} ${delay} ms round ${round}: ${cancelled.error ? 'cancelled' : 'done'}, edit ${refused}, ${Date.now() - started} ms`)
      await check(`${notes.ref} round ${round}`, notes)
    }
    const lost = missing(out + '/space', new Map([[notes.ref, [...notes.acknowledged.keys()]]]))
    if (lost.length) { failures++; console.log('  FAIL', notes.ref, 'missing from the log', lost.join(' ')) }
  }
}
await semio.close(); semio = await open()
for (const notes of all) await check(`new gateway ${notes.ref}`, notes)
await semio.close()
const escrow = leaks(out + '/server.log')
console.log('escrow readings', escrow.commands, 'grown', escrow.grown.length, escrow.grown.slice(0, 3).join(' | '))
console.log('VERDICT', `${all.length} series, ${all.reduce((sum, notes) => sum + notes.acknowledged.size, 0)} acknowledged, ${failures} failed checks, escrow grown ${escrow.grown.length}`)
process.exit(failures || escrow.grown.length ? 1 : 0)
