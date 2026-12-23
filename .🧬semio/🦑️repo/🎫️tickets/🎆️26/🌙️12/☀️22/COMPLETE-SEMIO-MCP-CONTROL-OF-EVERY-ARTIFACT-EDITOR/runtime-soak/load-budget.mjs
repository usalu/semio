// ⚖️ Cold-loads a cut of a kept event log in a new gateway under SEMIO_LOAD_TRACE: node load-budget.mjs <cut folder holding .semio> <out folder> <models> <catalog> <gateway>.
import {mkdirSync, rmSync, readFileSync, cpSync} from 'node:fs'
import {openSemio} from '../mcp-client.mjs'
const [from, out, models, catalog, gateway] = process.argv.slice(2)
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync(models, 'utf8'); process.env.SEMIO_LOAD_TRACE = '1'
rmSync(out, {recursive: true, force: true}); mkdirSync(out + '/space', {recursive: true}); cpSync(from + '/.semio', out + '/space/.semio', {recursive: true})
const semio = await openSemio(out + '/space', out + '/server.log', {gateway, catalog, startupMs: 180000})
const started = Date.now()
let answer
try { answer = await semio.client.callTool({name: 'history_get', arguments: {artifactRef: 'n1'}}, undefined, {timeout: 600000}) } catch (error) { answer = {isError: true, content: error.message} }
console.log(((Date.now() - started) / 1000).toFixed(1) + 's', answer.isError ? 'ERR ' + JSON.stringify(answer.structuredContent ?? answer.content).slice(0, 300) : 'loaded')
await semio.close().catch(() => {})
process.exit(0)
