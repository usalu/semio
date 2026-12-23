// 🐢️ Whether deleteBlock, duplicateBlock and patchBlocks end at all: one note with one block over set 1, then each prepare with a real block id and a long limit, with wall seconds and guest turns: node probe-slow-action.mjs
import {readFileSync, rmSync, mkdirSync} from 'node:fs'
import {join} from 'node:path'
import {openSemio} from './mcp-client.mjs'

process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync('.cache/native-mcp/sets/1/note/location.local-test.json', 'utf8')
process.env.SEMIO_LOAD_TRACE = '1'
const out = join(import.meta.dirname, '🗑️generated', 'slow-action'), folder = join(out, 'space'), log = join(out, 'server.log')
rmSync(out, {recursive: true, force: true})
mkdirSync(folder, {recursive: true})
const semio = await openSemio(folder, log, {gateway: '.cache/native-mcp/sets/1/gateway', catalog: '.cache/native-mcp/sets/1/catalog'})
let seen = 0
const trace = () => { const lines = readFileSync(log, 'utf8').split('\n').filter(line => line.startsWith('[load-trace]')); const fresh = lines.slice(seen); seen = lines.length; return fresh }
const call = async (name, args, label = name) => {
  const started = performance.now()
  let answer
  try { answer = await semio.client.callTool({name, arguments: args}, undefined, {timeout: 1800000}) }
  catch (error) { console.log(`${label}: ${((performance.now() - started) / 1000).toFixed(1)} s THREW ${error.message}`); return }
  const seconds = (performance.now() - started) / 1000
  await new Promise(done => setTimeout(done, 500))
  const lines = trace(), turns = lines.filter(line => / turn t=/.test(line)).length, polls = lines.filter(line => /drive_steps=/.test(line)).length
  console.log(`${label}: ${seconds.toFixed(1)} s, ${turns} command turns, ${polls} poll turns${answer.isError ? ` ERROR ${JSON.stringify(answer.structuredContent).slice(0, 300)}` : ''}`)
  return answer.structuredContent
}
const id = 'slow-1', target = {artifactRef: id}
const capability = verb => `note.s.note.note@1/*#editor.cmd.${verb}`
await call('artifact_create', {artifactId: id, kind: 's.note.note@1/*#editor'})
const added = await call('action_prepare', {capabilityId: capability('addBlock'), target, input: {kind: 'text'}}, 'prepare addBlock')
await call('action_invoke', {preparedActionHandle: added.preparedHandle}, 'invoke addBlock')
const block = (await call('artifact_state', {artifactRef: id})).untrusted.content.facets.document.value.json.blocks[0].id
console.log('block', block)
const inputOf = async (verb, id) => {
  const schema = (await call('capabilities_describe', {capabilityId: capability(verb)})).inputSchema
  return Object.fromEntries(Object.entries(schema.properties ?? {}).filter(([name]) => (schema.required ?? []).includes(name) || /ids?$/i.test(name)).map(([name, value]) => [name, /ids$/i.test(name) ? [id] : /id$/i.test(name) ? id : value.type === 'object' ? {} : value.enum?.[0] ?? (value.type === 'string' ? 'x' : 1)]))
}
// first every verb on the block that exists, then, as the harness sends them, on an id the note does not hold, each followed by one good call
for (const id of [block, 'harness']) for (const verb of ['moveBlock', 'duplicateBlock', 'patchBlocks', 'deleteBlock']) {
  const input = await inputOf(verb, id)
  console.log(verb, JSON.stringify(input))
  await call('action_prepare', {capabilityId: capability(verb), target, input}, `prepare ${verb} on ${id === block ? 'the block' : 'an unknown id'}`)
  if (id !== block) await call('action_prepare', {capabilityId: capability('duplicateBlock'), target, input: {blockId: block}}, `  good call after it`)
}
await semio.close()
process.exit(0)
