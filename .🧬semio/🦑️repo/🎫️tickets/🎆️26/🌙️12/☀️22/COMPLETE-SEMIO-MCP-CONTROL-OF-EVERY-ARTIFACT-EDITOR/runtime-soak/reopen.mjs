// 🚪️ Opens a copy of a kept workspace with a new gateway process and makes one edit: node reopen.mjs <workspace folder holding .semio> <out folder> <gateway>.
import {mkdirSync, rmSync, readFileSync, cpSync} from 'node:fs'
import {openSemio} from '../mcp-client.mjs'
import {missing} from './acked.mjs'
const [from, out, gateway] = process.argv.slice(2)
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync(process.env.SOAK_MODELS, 'utf8')
rmSync(out, {recursive: true, force: true}); mkdirSync(out + '/space', {recursive: true}); cpSync(from + '/.semio', out + '/space/.semio', {recursive: true})
const semio = await openSemio(out + '/space', out + '/server.log', {gateway, catalog: process.env.SOAK_CATALOG, startupMs: 180000})
const call = async (name, args) => {
  const started = Date.now()
  let answer
  try { answer = await semio.client.callTool({name, arguments: args}, undefined, {timeout: 400000}) } catch (error) { answer = {isError: true, content: error.message} }
  console.log(((Date.now() - started) / 1000).toFixed(1) + 's', name, answer.isError ? 'ERR' : 'ok', JSON.stringify(answer.structuredContent ?? answer.content).slice(0, 700))
  return answer.isError ? null : answer.structuredContent
}
const appId = 's.note.note@1/*#editor'
await call('artifact_open', {artifactRef: 'n1'})
await call('history_get', {artifactRef: 'n1'})
const prepared = await call('action_prepare', {capabilityId: 'note.s.note.note@1/*#editor.cmd.addBlock', target: {artifactRef: 'n1', pluginId: 'note', appId}, input: {kind: 'text', x: 10, y: 990}})
const invoked = prepared?.preparedHandle ? await call('action_invoke', {preparedActionHandle: prepared.preparedHandle}) : null
await semio.close()
const added = (invoked?.postconditions ?? []).filter(condition => condition.startsWith('edit:')).map(condition => condition.slice(5))
console.log('edit after reopen', added.length ? 'acknowledged' : 'NOT acknowledged', 'lost', missing(out + '/space', new Map([['n1', added]])).length)
process.exit(added.length ? 0 : 1)
