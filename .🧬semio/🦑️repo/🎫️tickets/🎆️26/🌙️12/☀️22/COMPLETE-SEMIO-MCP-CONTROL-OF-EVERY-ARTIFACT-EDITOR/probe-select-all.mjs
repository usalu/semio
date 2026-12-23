// 🔬️ Selects everything in a fresh note and prints the ids view_get then lists: node probe-select-all.mjs <gateway>
import {readFileSync, rmSync, mkdirSync} from 'node:fs'
import {join} from 'node:path'
import {openSemio} from './mcp-client.mjs'

const [gateway] = process.argv.slice(2)
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync('.cache/native-mcp/local-models/location.local-test.json', 'utf8')
const folder = join(import.meta.dirname, '🗑️generated', 'probe')
rmSync(folder, {recursive: true, force: true})
mkdirSync(folder, {recursive: true})
const semio = await openSemio(folder, join(folder, 'server.log'), {gateway, catalog: '.cache/native-mcp/src/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated'})
const call = async (name, args) => (await semio.client.callTool({name, arguments: args}, undefined, {timeout: 600000})).structuredContent
await call('artifact_create', {artifactId: 'probe-1', kind: 's.note.note@1/*#editor'})
const prepared = await call('action_prepare', {capabilityId: 'note.s.note.note@1/*#editor.cmd.addBlock', target: {artifactRef: 'probe-1'}, input: {kind: 'text'}})
if (prepared.preparedHandle) await call('action_invoke', {preparedActionHandle: prepared.preparedHandle})
else console.log(JSON.stringify(prepared).slice(0, 600))
const state = await call('artifact_state', {artifactRef: 'probe-1'})
const document = JSON.stringify(state.untrusted?.content?.facets?.document?.value?.json)
console.log(document.slice(0, 900))
const block = /"id":"(note-[^"]+|text-[^"]+)"/.exec(document)?.[1]
const all = await call('view_apply', {artifactRef: 'probe-1', locale: 'en', verbId: 'framework.selectAll', input: {}})
console.log('SELECTALL', JSON.stringify(all.invocation?.status ?? all).slice(0, 400))
console.log('LISTED', JSON.stringify((await call('view_get', {artifactRef: 'probe-1', locale: 'en', facets: ['selection']})).untrusted?.content?.selection?.value?.state).slice(0, 500))
await semio.close()
process.exit(0)
