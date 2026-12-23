// 🔬️ Selects the first block of a fresh note and prints what view_apply answers and what view_get then reads: node probe-select.mjs <gateway>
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
const applied = await call('view_apply', {artifactRef: 'probe-1', locale: 'en', verbId: 'framework.interactionSelect', input: {domainId: 'blocks', targets: JSON.stringify([{granularity: 'block', id: `note-play-block:${block}`}]), merge: 'replace'}})
console.log(block, JSON.stringify(applied).slice(0, 1500))
console.log(JSON.stringify((await call('view_get', {artifactRef: 'probe-1', locale: 'en', facets: ['selection']})).untrusted?.content).slice(0, 900))
const removal = await call('action_prepare', {capabilityId: 'note.s.note.note@1/*#editor.cmd.deleteSelection', target: {artifactRef: 'probe-1'}, input: {}})
console.log('PREPARE', JSON.stringify(removal).slice(0, 300))
if (removal.preparedHandle) console.log('INVOKE', JSON.stringify(await call('action_invoke', {preparedActionHandle: removal.preparedHandle})).slice(0, 300))
console.log('BLOCKS', JSON.stringify((await call('artifact_state', {artifactRef: 'probe-1'})).untrusted?.content?.facets?.document?.value?.json?.blocks).slice(0, 200))
console.log('AFTER', JSON.stringify((await call('view_get', {artifactRef: 'probe-1', locale: 'en', facets: ['selection']})).untrusted?.content?.selection?.value?.state).slice(0, 400))
await semio.close()
process.exit(0)
