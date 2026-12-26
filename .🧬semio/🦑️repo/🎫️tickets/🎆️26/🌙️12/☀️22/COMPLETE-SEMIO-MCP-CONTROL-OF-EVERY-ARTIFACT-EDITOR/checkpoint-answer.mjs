// 🔎️ Prints why commitCheckpoint answers an error on a fresh note: node checkpoint-answer.mjs <folder> <location.local-test.json> <catalog> <gateway>.
import {mkdirSync, rmSync, readFileSync} from 'node:fs'
import {openSemio} from './mcp-client.mjs'
const [folder, models, catalog, gateway] = process.argv.slice(2)
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync(models, 'utf8')
rmSync(folder, {recursive: true, force: true}); mkdirSync(folder, {recursive: true})
const s = await openSemio(folder, folder + '/log.txt', {gateway, catalog, startupMs: 60000})
const call = async (name, args) => { const started = Date.now(), r = await s.client.callTool({name, arguments: args}, undefined, {timeout: 600000}); console.log(name, ((Date.now() - started) / 1000).toFixed(1) + 's', r.isError ? 'ERR ' + JSON.stringify({...r.structuredContent, remedy: undefined, summary: undefined}).slice(0, 600) : 'ok'); return r.structuredContent }
await call('artifact_create', {artifactId: 'n1', kind: 's.note.note@1/*#editor'})
const revision = (await call('history_get', {artifactRef: 'n1'})).revision
await call('history_apply', {artifactRef: 'n1', verb: 'commitCheckpoint', expectedRevision: revision, idempotencyKey: 'cp'})
await s.close()
