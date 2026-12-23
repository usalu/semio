// ⏱️ Times and traces reads and edits on a copy of a workspace that already holds a long history: node perf-history.mjs <out folder> <space> <gateway> [edits]
import {mkdirSync, rmSync, readFileSync, statSync, writeFileSync, cpSync} from 'node:fs'
import {openSemio} from './mcp-client.mjs'

const [out, space, gateway, edits = '2'] = process.argv.slice(2)
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync('.cache/native-mcp/local-models/note/location.local-test.json', 'utf8')
const folder = out + '/space', log = out + '/server.log'
rmSync(out, {recursive: true, force: true})
mkdirSync(out, {recursive: true})
cpSync(space + '/.semio', folder + '/.semio', {recursive: true})
const semio = await openSemio(folder, log, {gateway, catalog: '.cache/native-mcp/src/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated', startupMs: 120000})
let offset = 0, calls = 0
const call = async (name, args) => {
  const started = performance.now()
  const answer = await semio.client.callTool({name, arguments: args}, undefined, {timeout: 900000})
  const seconds = (performance.now() - started) / 1000
  await new Promise(done => setTimeout(done, 300))
  let text = ''
  try { text = readFileSync(log).subarray(offset).toString(); offset = statSync(log).size } catch {}
  writeFileSync(`${out}/${++calls}-${name}.log`, text)
  console.log(`${seconds.toFixed(2)}s ${name} log ${(statSync(folder + '/.semio/events.semio').size / 1024).toFixed(0)}KB${answer.isError ? ` ERROR ${answer.structuredContent?.message ?? JSON.stringify(answer.content).slice(0, 400)}` : ''}`)
  return answer.structuredContent
}
await call('artifact_state', {artifactRef: 'n1', facets: ['document']})
await call('artifact_state', {artifactRef: 'n1', facets: ['document']})
for (let index = 0; index < +edits; index++) {
  const prepared = await call('action_prepare', {capabilityId: 'note.s.note.note@1/*#editor.cmd.addBlock', target: {artifactRef: 'n1', pluginId: 'note', appId: 's.note.note@1/*#editor'}, input: {kind: 'text', x: 10, y: 2000 + index}})
  if (prepared?.preparedHandle) await call('action_invoke', {preparedActionHandle: prepared.preparedHandle})
}
await semio.close()
process.exit(0)
