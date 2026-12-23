// ⏱️ Wall time and guest turns of single tool calls on one editor kind: node turn-cost.mjs <gateway> <kind> [--models <manifest>] (turns come from SEMIO_LOAD_TRACE on the server's stderr)
import {readFileSync, rmSync, mkdirSync} from 'node:fs'
import {join} from 'node:path'
import {openSemio, repoRoot} from './mcp-client.mjs'

const [gateway, kind, manifest = '.cache/native-mcp/local-models/location.local-test.json'] = process.argv.slice(2)
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync(manifest, 'utf8')
process.env.SEMIO_LOAD_TRACE = '1'
const out = join(import.meta.dirname, '🗑️generated', 'cost'), folder = join(out, 'space'), log = join(out, 'server.log')
rmSync(out, {recursive: true, force: true})
mkdirSync(folder, {recursive: true})
const semio = await openSemio(folder, log, {gateway, catalog: '.cache/native-mcp/src/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated'})
let seen = 0
const trace = () => { const lines = readFileSync(log, 'utf8').split('\n').filter(line => line.startsWith('[load-trace]')); const fresh = lines.slice(seen); seen = lines.length; return fresh }
const call = async (name, args) => {
  const started = performance.now()
  const answer = await semio.client.callTool({name, arguments: args}, undefined, {timeout: 3600000})
  const seconds = (performance.now() - started) / 1000
  await new Promise(done => setTimeout(done, 500))
  const lines = trace(), turns = lines.filter(line => / turn t=/.test(line)), steps = lines.map(line => /drive_steps=(\d+)/.exec(line)?.[1]).filter(Boolean).map(Number)
  const total = steps.reduce((sum, value) => sum + value, 0)
  console.log(`${name}: ${seconds.toFixed(1)} s, ${turns.length} command turns, ${steps.length} poll turns, ${total} drive steps, ${steps.length ? (seconds / steps.length * 1000).toFixed(0) : '-'} ms per poll turn${answer.isError ? ` ERROR ${JSON.stringify(answer.structuredContent).slice(0, 300)}` : ''}`)
  return answer.structuredContent
}
const id = 'cost-1'
await call('artifact_create', {artifactId: id, kind})
await call('artifact_state', {artifactRef: id})
await call('artifact_state', {artifactRef: id})
const found = await call('capabilities_search', {query: '', limit: 100, owner: JSON.parse(readFileSync(join(import.meta.dirname, 'editor-roster.json'), 'utf8')).artifactKinds.find(row => row.artifactKind === kind).owningPlugin})
const capability = found.results.find(row => /\.(addBlock|add\w*)$/.test(row.capabilityId))?.capabilityId
if (capability) {
  const description = await call('capabilities_describe', {capabilityId: capability})
  const input = Object.fromEntries((description.inputSchema.required ?? []).map(key => [key, description.inputSchema.properties[key].enum?.[0] ?? (description.inputSchema.properties[key].type === 'string' ? 'harness' : 1)]))
  const prepared = await call('action_prepare', {capabilityId: capability, target: {artifactRef: id}, input})
  if (prepared?.preparedHandle) await call('action_invoke', {preparedActionHandle: prepared.preparedHandle})
}
await semio.close()
process.exit(0)
