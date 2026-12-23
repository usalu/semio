// ⏱️ Times and traces single tool calls on the note editor: node perf-note.mjs <out folder> <gateway> [reads] [edits]
import {mkdirSync, rmSync, readFileSync, statSync, writeFileSync} from 'node:fs'
import {openSemio} from './mcp-client.mjs'

const [out, gateway, reads = '2', edits = '1'] = process.argv.slice(2)
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync('.cache/native-mcp/local-models/note/location.local-test.json', 'utf8')
const folder = out + '/space', log = out + '/server.log'
rmSync(out, {recursive: true, force: true})
mkdirSync(folder, {recursive: true})
const semio = await openSemio(folder, log, {gateway, catalog: '.cache/native-mcp/src/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated', startupMs: 60000})
let offset = 0, calls = 0
const call = async (name, args) => {
  const started = performance.now()
  const answer = await semio.client.callTool({name, arguments: args}, undefined, {timeout: 3600000})
  const seconds = (performance.now() - started) / 1000
  await new Promise(done => setTimeout(done, 300))
  let text = ''
  try { text = readFileSync(log).subarray(offset).toString(); offset = statSync(log).size } catch {}
  writeFileSync(`${out}/${++calls}-${name}.log`, text)
  const lines = text.split('\n'), polls = lines.filter(line => /poll-turn drive_steps=/.test(line)), steps = polls.map(line => +/drive_steps=(\d+)/.exec(line)[1])
  console.log(`${seconds.toFixed(2)}s ${name} polls=${polls.length} steps=${steps.reduce((sum, value) => sum + value, 0)}${answer.isError ? ` ERROR ${answer.structuredContent?.message ?? JSON.stringify(answer.content).slice(0, 400)}` : ''}`)
  return answer.structuredContent
}
await call('artifact_create', {artifactId: 'n1', kind: 's.note.note@1/*#editor'})
for (let index = 0; index < +reads; index++) await call('artifact_state', {artifactRef: 'n1', facets: ['document']})
for (let index = 0; index < +edits; index++) {
  const prepared = await call('action_prepare', {capabilityId: 'note.s.note.note@1/*#editor.cmd.addBlock', target: {artifactRef: 'n1', pluginId: 'note', appId: 's.note.note@1/*#editor'}, input: {kind: 'text', x: 10 + index, y: 20}})
  if (prepared?.preparedHandle) await call('action_invoke', {preparedActionHandle: prepared.preparedHandle})
}
if (+edits) await call('history_get', {artifactRef: 'n1'})
await semio.close()
process.exit(0)
