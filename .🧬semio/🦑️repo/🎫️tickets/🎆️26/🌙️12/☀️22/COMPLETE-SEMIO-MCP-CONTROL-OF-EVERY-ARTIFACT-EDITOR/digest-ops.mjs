// 🔁️ On a copy of a stored note: history_get, undo, redo, one new edit, close, reopen, each timed and checked; also writes state, revision and history to compare two note models: node digest-ops.mjs <stored folder> <out folder> <gateway>
import {cpSync, mkdirSync, readFileSync, rmSync, writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {isDeepStrictEqual} from 'node:util'
import {openSemio} from './mcp-client.mjs'

const [from, out, gateway] = process.argv.slice(2)
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync(process.env.SOAK_MODELS, 'utf8')
rmSync(out, {recursive: true, force: true})
mkdirSync(join(out, 'space'), {recursive: true})
cpSync(join(from, '.semio'), join(out, 'space', '.semio'), {recursive: true})
const open = () => openSemio(join(out, 'space'), join(out, 'server.log'), {gateway, catalog: process.env.SOAK_CATALOG, startupMs: 180000})
let semio = await open()
const problems = []
const call = async (label, name, args) => {
  const started = Date.now()
  let answer
  try { answer = await semio.client.callTool({name, arguments: args}, undefined, {timeout: 2400000}) }
  catch (error) { answer = {isError: true, structuredContent: {message: error.message}} }
  console.log(`${label}: ${((Date.now() - started) / 1000).toFixed(1)} s${answer.isError ? ` ERROR ${JSON.stringify(answer.structuredContent).slice(0, 400)}` : ''}`)
  if (answer.isError) problems.push(label)
  return answer.structuredContent ?? {}
}
const id = 'n1'
const history = async label => call(label, 'history_get', {artifactRef: id, limit: 100})
const state = async label => (await call(label, 'artifact_state', {artifactRef: id})).untrusted?.content?.facets?.document?.value?.json
const stamp = async label => (await call(label, 'artifact_snapshot', {artifactId: id})).contentStamp
const entries = answer => (answer.untrusted?.content?.entries ?? []).map(entry => ({editId: entry.editId, applied: entry.applied, verb: entry.verb, entrySeq: entry.entrySeq}))

const first = await history('history_get (cold)')
const opened = await state('state')
writeFileSync(join(out, 'as-opened.json'), JSON.stringify({document: opened, revision: first.revision, entries: entries(first), checkpoints: first.untrusted?.content?.checkpoints, alternatives: first.untrusted?.content?.alternatives, stamp: await stamp('snapshot')}, null, 1))
console.log(`revision ${JSON.stringify(first.revision)}, ${entries(first).length} entries, ${opened?.blocks?.length} blocks`)
if (process.env.DIGEST_OPS !== 'read') {
  const apply = async verb => call(verb, 'history_apply', {artifactRef: id, verb, expectedRevision: (await history(`history_get before ${verb}`)).revision, idempotencyKey: `digest-${verb}-${Date.now()}`})
  await apply('undo')
  const undone = await state('state after undo')
  if (isDeepStrictEqual(undone, opened)) problems.push('undo changed nothing')
  await apply('redo')
  if (!isDeepStrictEqual(await state('state after redo'), opened)) problems.push('redo did not bring the document back')
  const prepared = await call('prepare addBlock', 'action_prepare', {capabilityId: 'note.s.note.note@1/*#editor.cmd.addBlock', target: {artifactRef: id}, input: {kind: 'text'}})
  await call('invoke addBlock', 'action_invoke', {preparedActionHandle: prepared.preparedHandle, ...(prepared.expectedRevision ? {expectedRevision: prepared.expectedRevision} : {})})
  const edited = await state('state after the edit')
  if (edited?.blocks?.length !== (opened?.blocks?.length ?? 0) + 1) problems.push(`the new edit left ${edited?.blocks?.length} blocks`)
  const beforeClose = await history('history_get before close')
  await semio.close()
  semio = await open()
  const after = await history('history_get after reopen (cold)')
  if (!isDeepStrictEqual(await state('state after reopen'), edited)) problems.push('the reopened document differs')
  writeFileSync(join(out, 'reopen.json'), JSON.stringify({beforeClose: {revision: beforeClose.revision, entries: entries(beforeClose)}, afterReopen: {revision: after.revision, entries: entries(after)}}, null, 1))
  if (!isDeepStrictEqual(entries(after), entries(beforeClose))) problems.push('the reopened history differs')
  if (!isDeepStrictEqual(after.revision, beforeClose.revision)) problems.push(`the reopened revision differs: ${JSON.stringify(beforeClose.revision)} → ${JSON.stringify(after.revision)}`)
}
console.log(problems.length ? `WRONG: ${problems.join('; ')}` : 'all answers right')
await semio.close().catch(() => {})
process.exit(problems.length ? 1 : 0)
