// ⏱️ One create (with its genesis codec call) and two prints of the same empty document, each timed:
// node codec-times.mjs <out folder> <gateway> <catalog> <location manifest> <app id>
import {mkdirSync, readFileSync, rmSync} from 'node:fs'
import {openSemio} from '../mcp-client.mjs'
const [out, gateway, catalog, models, appId] = process.argv.slice(2)
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync(models, 'utf8')
rmSync(out, {recursive: true, force: true})
mkdirSync(out + '/space', {recursive: true})
const semio = await openSemio(out + '/space', out + '/server.log', {gateway, catalog, startupMs: 300000})
const call = async (name, args) => (await semio.client.callTool({name, arguments: args}, undefined, {timeout: 900000}))
const timed = async (label, name, args) => {
  const started = Date.now()
  let value = (await call(name, args)).structuredContent
  const jobHandle = value?.jobHandle
  while (jobHandle && /RUNNING|QUEUED|PENDING/.test(value?.status)) {
    await new Promise(done => setTimeout(done, 500))
    value = (await call('job_get', {jobHandle})).structuredContent
  }
  console.log(`${label}: ${((Date.now() - started) / 1000).toFixed(1)} s ${value?.ok === false || value?.code ? JSON.stringify(value).slice(0, 300) : value?.status ?? 'ok'}`)
}
await timed('artifact_create', 'artifact_create', {artifactId: 'one', kind: appId})
await timed('artifact_state 1', 'artifact_state', {artifactRef: 'one'})
await timed('artifact_state 2', 'artifact_state', {artifactRef: 'one'})
await timed('artifact_state 3', 'artifact_state', {artifactRef: 'one'})
await timed('second artifact_create', 'artifact_create', {artifactId: 'two', kind: appId})
await timed('artifact_state of the second', 'artifact_state', {artifactRef: 'two'})
await semio.close()
process.exit(0)
