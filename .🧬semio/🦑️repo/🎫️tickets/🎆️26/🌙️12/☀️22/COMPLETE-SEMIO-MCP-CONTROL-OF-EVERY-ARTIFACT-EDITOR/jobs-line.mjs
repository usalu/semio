// 🧵️ Which line does an edit land on after a checkout (scenario `checkout`), a checkout then a revert (`revert`), and the same with an alternative (`alternative`)? add, add, revert to the first, add, read; then the same after an undo for
// comparison, and both again from a new gateway. Arguments: as jobs-live.mjs, then the scenario.
import {mkdirSync, rmSync, readFileSync} from 'node:fs'
import {openSemio} from './mcp-client.mjs'
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync(process.argv[3], 'utf8')
const folder = process.argv[2]; rmSync(folder, {recursive: true, force: true}); mkdirSync(folder, {recursive: true})
const open = () => openSemio(folder, folder + '/log.txt', {gateway: process.argv[5], catalog: process.argv[4], startupMs: 60000})
let s = await open()
const call = async (name, args) => { const r = await s.client.callTool({name, arguments: args}, undefined, {timeout: 600000}); if (r.isError) console.log(name, 'ERR', JSON.stringify(r.structuredContent).slice(0, 300)); return r.structuredContent }
let artifactRef
const read = async label => {
  const state = await call('artifact_state', {artifactRef, facets: ['document']})
  const history = await call('history_get', {artifactRef})
  console.log(label.padEnd(34), 'blocks y', JSON.stringify([...(state?.untrusted?.content?.facets?.document?.value?.dsl ?? '').matchAll(/^\s+\w+ id=\S+[^\n]*? y=(\S+)/gmu)].map(match => Number(match[1])).sort((a, b) => a - b)), 'cursor', history?.cursor, 'entries', (history?.untrusted?.content?.entries ?? []).filter(entry => entry.editId).map(entry => `${entry.entrySeq}:${entry.applied === false ? 'off' : 'on'}`).join(' '))
  return history
}
const add = async y => { const p = await call('action_prepare', {capabilityId: 'note.s.note.note@1/*#editor.cmd.addBlock', target: {artifactRef, pluginId: 'note', appId: 's.note.note@1/*#editor'}, input: {kind: 'text', x: 10, y}}); const done = await call('action_invoke', {preparedActionHandle: p.preparedHandle, expectedRevision: p.expectedRevision}); console.log(`invoke y=${y}`, done?.status, done?.revisionAfter?.headEditId) }
const scenario = process.argv[6]
const verb = async (name, args = {}) => { const h = await call('history_get', {artifactRef}); const done = await call('history_apply', {artifactRef, verb: name, expectedRevision: h.revision, ...args}); await read(`after ${name}`); return done }
const first = async () => (await call('history_get', {artifactRef})).untrusted.content.entries.filter(entry => entry.revertible).sort((a, b) => a.entrySeq - b.entrySeq)[0].entrySeq
artifactRef = scenario
await call('artifact_create', {artifactId: scenario, kind: 's.note.note@1/*#editor'})
await add(20); await add(60)
await verb('commitCheckpoint', {idempotencyKey: 'cp'})
const checkpoint = (await call('history_get', {artifactRef})).untrusted.content.checkpoints.at(-1).id
if (scenario === 'alternative') { await add(100); await verb('createAlternative', {name: 'Zweig', idempotencyKey: 'alt'}); await add(140) }
await verb('checkoutCheckpoint', {checkpointId: checkpoint})
await add(180); await read('edit after the checkout')
if (scenario !== 'checkout') { await verb('revertToCommand', {entrySeq: await first()}) }
await add(220); await read('edit after it')
await s.close(); s = await open()
await read('new gateway')
await add(260); await read('edit after the reopen')
await s.close()
