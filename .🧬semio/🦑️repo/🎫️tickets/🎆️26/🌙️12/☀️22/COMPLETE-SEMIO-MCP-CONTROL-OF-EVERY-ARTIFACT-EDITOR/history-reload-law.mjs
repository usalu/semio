// ⚖️ LAW on a real document: history_get lists the same rows live and from a new gateway, after edits, undo, redo, a checkpoint, an alternative and a
// restore. Arguments: as jobs-live.mjs (note model). Exits 1 on the first difference.
import {mkdirSync, rmSync, readFileSync} from 'node:fs'
import {openSemio} from './mcp-client.mjs'
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync(process.argv[3], 'utf8')
const folder = process.argv[2]; rmSync(folder, {recursive: true, force: true}); mkdirSync(folder, {recursive: true})
const open = () => openSemio(folder, folder + '/log.txt', {gateway: process.argv[5], catalog: process.argv[4], startupMs: 60000})
let s = await open()
const call = async (name, args) => { const r = await s.client.callTool({name, arguments: args}, undefined, {timeout: 600000}); if (r.isError) console.log(name, 'ERR', JSON.stringify(r.structuredContent).slice(0, 300)); return r.structuredContent }
let artifactRef
const add = async y => { const p = await call('action_prepare', {capabilityId: 'note.s.note.note@1/*#editor.cmd.addBlock', target: {artifactRef, pluginId: 'note', appId: 's.note.note@1/*#editor'}, input: {kind: 'text', x: 10, y}}); const done = await call('action_invoke', {preparedActionHandle: p.preparedHandle, expectedRevision: p.expectedRevision}); console.log(`invoke y=${y}`, done?.status, done?.revisionAfter?.headEditId) }
const verb = async (name, args = {}) => { const h = await call('history_get', {artifactRef}); return call('history_apply', {artifactRef, verb: name, expectedRevision: h.revision, idempotencyKey: `${name}-${h.revision.cursor}`, ...args}) }
const rows = async () => (await call('history_get', {artifactRef, limit: 200})).untrusted.content.entries.map(entry => [entry.editId ?? null, entry.transitionId ?? null, entry.applied])
const failed = []
const same = async step => {
  const live = await rows()
  await s.close(); s = await open(); await call('artifact_open', {artifactId: artifactRef})
  const reloaded = await rows()
  const equal = JSON.stringify(live) === JSON.stringify(reloaded)
  console.log(equal ? 'ok  ' : 'FAIL', step, equal ? `${live.length} row(s)` : `${JSON.stringify(live)} != ${JSON.stringify(reloaded)}`)
  if (!equal) failed.push(step)
}
artifactRef = 'reload-law'
await call('artifact_create', {artifactId: artifactRef, kind: 's.note.note@1/*#editor'})
await add(20); await add(60); await same('two edits')
await verb('undo'); await same('undo')
await verb('redo'); await same('redo')
await verb('commitCheckpoint'); await same('checkpoint')
await verb('createAlternative', {name: 'Zweig'}); await add(100); await same('an edit on an alternative')
const first = (await call('history_get', {artifactRef})).untrusted.content.entries.filter(entry => entry.revertible).sort((a, b) => a.entrySeq - b.entrySeq)[0]
await verb('revertToCommand', {entrySeq: first.entrySeq}); await same('restore')
await s.close()
process.exit(failed.length ? 1 : 0)
