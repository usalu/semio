// 🔬️ One action on a fresh document, printing the whole answer: node probe-action.mjs <gateway> <kind> <capabilityId> <input json>
import {readFileSync, rmSync, mkdirSync} from 'node:fs'
import {join} from 'node:path'
import {openSemio} from './mcp-client.mjs'

const [gateway, kind, capabilityId, input] = process.argv.slice(2)
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync('.cache/native-mcp/local-models/location.local-test.json', 'utf8')
const folder = join(import.meta.dirname, '🗑️generated', 'probe')
rmSync(folder, {recursive: true, force: true})
mkdirSync(folder, {recursive: true})
const semio = await openSemio(folder, join(folder, 'server.log'), {gateway, catalog: '.cache/native-mcp/src/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated'})
const call = async (name, args) => (await semio.client.callTool({name, arguments: args}, undefined, {timeout: 600000}))
await call('artifact_create', {artifactId: 'probe-1', kind})
const described = await call('capabilities_describe', {capabilityId})
console.log(JSON.stringify(described.structuredContent.inputSchema))
const answer = await call('action_prepare', {capabilityId, target: {artifactRef: 'probe-1'}, input: JSON.parse(input)})
console.log(JSON.stringify(answer.structuredContent))
await semio.close()
process.exit(0)
