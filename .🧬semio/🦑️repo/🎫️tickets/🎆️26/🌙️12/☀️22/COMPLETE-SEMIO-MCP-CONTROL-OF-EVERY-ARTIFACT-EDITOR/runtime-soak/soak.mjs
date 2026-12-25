// 🛁️ Soak of one gateway on the note editor: node soak.mjs <out folder> <gateway> [edits] [opens]. Prints resident memory, open instances and call seconds as they evolve.
import {mkdirSync, rmSync, readFileSync, appendFileSync, writeFileSync} from 'node:fs'
import {execFileSync} from 'node:child_process'
import {openSemio} from '../mcp-client.mjs'
import {missing} from './acked.mjs'
import {leaks} from './escrow.mjs'
import {roomy} from './memory.mjs'
process.env.SEMIO_ESCROW_TRACE = '1'
const acknowledged = new Map()

const [out, gateway, edits = '50', opens = '20'] = process.argv.slice(2)
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync(process.env.SOAK_MODELS, 'utf8')
rmSync(out, {recursive: true, force: true}); mkdirSync(out + '/space', {recursive: true})
const semio = await openSemio(out + '/space', out + '/server.log', {gateway, catalog: process.env.SOAK_CATALOG, startupMs: 120000})
console.log('tools', [...semio.tools.keys()].join(' '))
const resident = () => execFileSync('ps', ['-axww', '-o', 'rss=,command='], {maxBuffer: 1 << 26}).toString().split('\n').filter(line => line.includes(out.split('/').slice(-2).join('/') + '/space') && line.includes(' stdio ') && !line.includes('capacity run')).map(line => Math.round(parseInt(line) / 1024)).join('+') + ' MB'
const call = async (name, args) => {
  const started = performance.now()
  let answer
  try { answer = await semio.client.callTool({name, arguments: args}, undefined, {timeout: 200000}) } catch (error) { answer = {isError: true, content: error.message} }
  const seconds = +((performance.now() - started) / 1000).toFixed(1)
  appendFileSync(out + '/calls.jsonl', JSON.stringify({name, seconds, error: !!answer.isError, answer: JSON.stringify(answer.structuredContent ?? answer.content).slice(0, 600)}) + '\n')
  if (answer.isError) console.log('ERROR', name, seconds, JSON.stringify(answer.structuredContent ?? answer.content).slice(0, 400))
  return {seconds, value: answer.structuredContent, error: !!answer.isError}
}
const appId = 's.note.note@1/*#editor'
const edit = async (artifactRef, y) => {
  const prepared = await call('action_prepare', {capabilityId: 'note.s.note.note@1/*#editor.cmd.addBlock', target: {artifactRef, pluginId: 'note', appId}, input: {kind: 'text', x: 10, y}})
  if (!prepared.value?.preparedHandle) return {prepare: prepared.seconds, invoke: null, ok: false}
  const invoked = await call('action_invoke', {preparedActionHandle: prepared.value.preparedHandle})
  for (const condition of invoked.value?.postconditions ?? []) if (condition.startsWith('edit:')) acknowledged.set(artifactRef, [...(acknowledged.get(artifactRef) ?? []), condition.slice(5)])
  return {prepare: prepared.seconds, invoke: invoked.seconds, ok: !invoked.error}
}
await call('artifact_create', {artifactId: 'n1', kind: appId})
console.log('after create', resident())
let failed = 0, blocked = 0
const memory = []
for (let index = 1; index <= +edits; index++) {
  if (index % 10 === 0) await roomy()
  const done = await edit('n1', 20 * index)
  if (!done.ok) failed++
  if (index % 5 === 0 || index === 1) console.log('edit', index, 'prepare', done.prepare, 'invoke', done.invoke, 'failed', failed, resident())
  if (index % 10 === 0) { memory.push(parseInt(resident()) || 0); console.log('memory after edit', index, memory.at(-1), 'MB') }
  if (failed) { console.log('STOPPED at edit', index, 'not acknowledged; workspace kept at', out); break }
}
for (let index = 1; index <= +opens; index++) {
  const id = 'm' + index
  const created = await call('artifact_create', {artifactId: id, kind: appId})
  const done = created.error ? {ok: false} : await edit(id, 20)
  const closed = semio.tools.has('artifact_close') ? await call('artifact_close', {artifactRef: id}) : null
  console.log('open', index, 'create', created.seconds, 'prepare', done.prepare, 'invoke', done.invoke, closed ? 'close ' + closed.seconds : '', resident())
  if (created.error || !done.ok) { blocked++; console.log('STOPPED at open', index, '; workspace kept at', out); break }
}
const late = await edit('n1', 5)
console.log('last edit on n1 prepare', late.prepare, 'invoke', late.invoke, resident())
await semio.close()
const lost = missing(out + '/space', acknowledged)
console.log('acknowledged', [...acknowledged.values()].flat().length, 'lost', lost.length, lost.slice(0, 8).join(' '))
const escrow = leaks(out + '/server.log')
console.log('escrow readings', escrow.commands, 'grown', escrow.grown.length, escrow.grown.slice(0, 3).join(' | '))
writeFileSync(out + '/acknowledged.json', JSON.stringify(acknowledged.get('n1') ?? []))
const done = (acknowledged.get('n1') ?? []).length, short = done < +edits
const middle = memory[Math.floor(memory.length / 2) - 1], growing = memory.length >= 10 && memory.at(-1) > middle * 1.1
console.log('VERDICT', `${done}/${edits} edits acknowledged, ${lost.length} lost, ${blocked} other documents blocked, escrow grown ${escrow.grown.length} of ${escrow.commands} readings, resident MB every 10 edits ${memory.join(' ')}${growing ? ' STILL GROWING' : ''}`)
process.exit(growing || short || blocked || lost.length || escrow.grown.length || !escrow.commands ? 1 : 0)
