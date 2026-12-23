// 🔬️ Selects the first block of a fresh note and reads the selection back through further view_apply calls, without and with a view_get in between: node probe-select3.mjs <gateway>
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
const timed = async (label, name, args, pick) => {
  const start = Date.now()
  const reply = await call(name, args)
  console.log(label, Date.now() - start, 'ms', JSON.stringify(pick(reply) ?? reply).slice(0, 500))
  return reply
}
await call('artifact_create', {artifactId: 'probe-1', kind: 's.note.note@1/*#editor'})
const prepared = await call('action_prepare', {capabilityId: 'note.s.note.note@1/*#editor.cmd.addBlock', target: {artifactRef: 'probe-1'}, input: {kind: 'text'}})
await call('action_invoke', {preparedActionHandle: prepared.preparedHandle})
const state = await call('artifact_state', {artifactRef: 'probe-1'})
const block = /"id":"(text-[^"]+)"/.exec(JSON.stringify(state.untrusted?.content?.facets?.document?.value?.json))?.[1]
const select = (label, targets, merge) => timed(label, 'view_apply', {artifactRef: 'probe-1', locale: 'en', verbId: 'framework.interactionSelect', input: {domainId: 'blocks', targets: JSON.stringify(targets), merge}}, reply => reply.invocation?.untrusted?.content?.output?.interactionView?.selection)
const read = label => timed(label, 'view_get', {artifactRef: 'probe-1', locale: 'en', facets: ['selection']}, reply => reply.untrusted?.content?.selection?.value?.state?.selection ?? reply.untrusted?.content)
await select('select', [{granularity: 'block', id: block}], 'replace')
await select('again', [], 'toggle')
await select('third', [], 'toggle')
await read('get')
await select('after-get', [], 'toggle')
await read('get2')
await semio.close()
process.exit(0)
