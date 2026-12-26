// 🚪️ What the first and the second document of one plugin cost in one gateway: node two-documents.mjs <out> <gateway> <catalog> <models>.
import {mkdirSync, rmSync, readFileSync, writeFileSync} from 'node:fs'
import {openSemio} from './mcp-client.mjs'
const [out, gateway, catalog, models] = process.argv.slice(2)
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync(models, 'utf8'); process.env.SEMIO_LOAD_TRACE = '1'
rmSync(out, {recursive: true, force: true}); mkdirSync(out + '/space', {recursive: true})
const started = Date.now(), s = await openSemio(out + '/space', out + '/server.log', {gateway, catalog, startupMs: 180000})
console.log('gateway ready', ((Date.now() - started) / 1000).toFixed(1), 's')
for (const id of ['one', 'two', 'three']) {
  writeFileSync(`${out}/begin-${id}`, '')
  const begun = Date.now()
  let answer = await s.client.callTool({name: 'artifact_create', arguments: {artifactId: id, kind: 's.note.note@1/*#editor'}}, undefined, {timeout: 600000}), value = answer.structuredContent
  while (value?.jobHandle && /RUNNING|QUEUED|PENDING/.test(value.status ?? '')) { await new Promise(done => setTimeout(done, 500)); value = {...(await s.client.callTool({name: 'job_get', arguments: {jobHandle: value.jobHandle}})).structuredContent, jobHandle: value.jobHandle} }
  console.log('create', id, ((Date.now() - begun) / 1000).toFixed(1), 's', answer.isError ? 'ERR' : 'ok', 'at', new Date().toISOString().slice(11, 23))
  const read = Date.now()
  await s.client.callTool({name: 'history_get', arguments: {artifactRef: id}}, undefined, {timeout: 600000})
  console.log('history_get', id, ((Date.now() - read) / 1000).toFixed(2), 's')
}
await s.close(); process.exit(0)
