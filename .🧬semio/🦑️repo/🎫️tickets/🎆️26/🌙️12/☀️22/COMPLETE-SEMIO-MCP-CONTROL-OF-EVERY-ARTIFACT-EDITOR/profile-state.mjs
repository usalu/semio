// 🌱️ Creates one document of an app and prints the whole answer of its job: node create-one.mjs <out folder> <gateway> <catalog> <location manifest> <app id>
import {mkdirSync, readFileSync, rmSync} from 'node:fs'
import {openSemio} from './mcp-client.mjs'
const [out, gateway, catalog, models, appId] = process.argv.slice(2)
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync(models, 'utf8')
rmSync(out, {recursive: true, force: true}); mkdirSync(out + '/space', {recursive: true})
const semio = await openSemio(out + '/space', out + '/server.log', {gateway, catalog, startupMs: 120000}), started = Date.now()
const call = async (name, args) => (await semio.client.callTool({name, arguments: args}, undefined, {timeout: 600000}))
let answer = await call('artifact_create', {artifactId: 'one', kind: appId}), value = answer.structuredContent
while (value?.jobHandle && /RUNNING|QUEUED|PENDING/.test(value.status)) { await new Promise(done => setTimeout(done, 2000)); value = {...(await call('job_get', {jobHandle: value.jobHandle})).structuredContent, jobHandle: value.jobHandle} }
console.log(((Date.now() - started) / 1000).toFixed(1), 's', JSON.stringify(value ?? answer.content).slice(0, 4000))
const state = Date.now(), printed = await call("artifact_state", {artifactRef: "one"})
console.log("artifact_state", ((Date.now() - state) / 1000).toFixed(1), "s", JSON.stringify(printed.structuredContent ?? printed.content).slice(0, 600))
await semio.close(); process.exit(0)
