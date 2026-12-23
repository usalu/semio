// 🔬️ One edit, undo and redo on a fresh note over set 1: keeps the workspace and writes the document facet before undo, after undo and after redo: node probe-redo.mjs
import {readFileSync, rmSync, mkdirSync, writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {openSemio} from './mcp-client.mjs'

process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync('.cache/native-mcp/sets/1/note/location.local-test.json', 'utf8')
const out = join(import.meta.dirname, '🗑️generated', 'redo'), folder = join(out, 'space')
rmSync(out, {recursive: true, force: true})
mkdirSync(folder, {recursive: true})
const semio = await openSemio(folder, join(out, 'server.log'), {gateway: '.cache/native-mcp/sets/1/gateway', catalog: '.cache/native-mcp/sets/1/catalog'})
const call = async (name, args) => (await semio.client.callTool({name, arguments: args}, undefined, {timeout: 600000})).structuredContent
const read = async when => {
  const state = await call('artifact_state', {artifactRef: 'redo-1'})
  const value = {stamp: (await call('artifact_snapshot', {artifactId: 'redo-1'})).contentStamp?.contentSha256, json: state.untrusted?.content?.facets?.document?.value?.json}
  writeFileSync(join(out, `${when}.json`), JSON.stringify(value, null, 1))
  console.log(when, value.stamp, JSON.stringify(value.json)?.slice(0, 200))
}
const apply = async verb => {
  const {revision} = await call('history_get', {artifactRef: 'redo-1', limit: 1})
  console.log(verb, JSON.stringify(await call('history_apply', {artifactRef: 'redo-1', verb, expectedRevision: revision, idempotencyKey: `redo-1-${verb}-${Date.now()}`})).slice(0, 300))
}
await call('artifact_create', {artifactId: 'redo-1', kind: 's.note.note@1/*#editor'})
const prepared = await call('action_prepare', {capabilityId: 'note.s.note.note@1/*#editor.cmd.addBlock', target: {artifactRef: 'redo-1'}, input: {kind: 'text'}})
await call('action_invoke', {preparedActionHandle: prepared.preparedHandle, ...(prepared.expectedRevision ? {expectedRevision: prepared.expectedRevision} : {})})
await read('before-undo')
await apply('undo')
await read('after-undo')
await apply('redo')
await read('after-redo')
await semio.close()
process.exit(0)
