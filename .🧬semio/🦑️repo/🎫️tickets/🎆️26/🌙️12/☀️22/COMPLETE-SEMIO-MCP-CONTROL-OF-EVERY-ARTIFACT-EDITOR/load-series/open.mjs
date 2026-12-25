// ⏱️ Opens a cut of a stored note in a fresh gateway, times history_get and keeps the gateway's trace: node open.mjs <folder holding .semio> <out folder> <gateway>.
import {mkdirSync, rmSync, readFileSync, cpSync} from 'node:fs'
import {openSemio} from '../mcp-client.mjs'
const [from, out, gateway] = process.argv.slice(2)
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync(process.env.SOAK_MODELS, 'utf8')
rmSync(out, {recursive: true, force: true}); mkdirSync(out + '/space', {recursive: true}); cpSync(from + '/.semio', out + '/space/.semio', {recursive: true})
const semio = await openSemio(out + '/space', out + '/server.log', {gateway, catalog: process.env.SOAK_CATALOG, startupMs: 180000})
const started = Date.now()
let answer
try { answer = await semio.client.callTool({name: 'history_get', arguments: {artifactRef: 'n1'}}, undefined, {timeout: +(process.env.OPEN_LIMIT_MS ?? 600000)}) } catch (error) { answer = {isError: true, content: error.message} }
console.log('history_get', ((Date.now() - started) / 1000).toFixed(1) + 's', answer.isError ? 'ERR ' + JSON.stringify(answer.structuredContent ?? answer.content).slice(0, 4000) : 'ok')
await semio.close().catch(() => {})
process.exit(0)
