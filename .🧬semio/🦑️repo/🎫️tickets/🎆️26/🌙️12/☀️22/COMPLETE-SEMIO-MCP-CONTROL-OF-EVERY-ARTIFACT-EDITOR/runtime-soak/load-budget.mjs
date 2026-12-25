// ⚖️ Cold-loads a cut of a kept event log in a new gateway under SEMIO_LOAD_TRACE: node load-budget.mjs <cut folder holding .semio> <out folder> <models> <catalog> <gateway>.
import {mkdirSync, rmSync, readFileSync, cpSync} from 'node:fs'
import {openSemio} from '../mcp-client.mjs'
const [from, out, models, catalog, gateway, acknowledged] = process.argv.slice(2)
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync(models, 'utf8'); process.env.SEMIO_LOAD_TRACE = '1'
rmSync(out, {recursive: true, force: true}); mkdirSync(out + '/space', {recursive: true}); cpSync(from + '/.semio', out + '/space/.semio', {recursive: true})
const semio = await openSemio(out + '/space', out + '/server.log', {gateway, catalog, startupMs: 180000})
const started = Date.now()
let answer
try { answer = await semio.client.callTool({name: 'history_get', arguments: {artifactRef: 'n1'}}, undefined, {timeout: 600000}) } catch (error) { answer = {isError: true, content: error.message} }
const seconds = ((Date.now() - started) / 1000).toFixed(1)
console.log(seconds + 's', answer.isError ? 'ERR ' + JSON.stringify(answer.structuredContent ?? answer.content).slice(0, 300) : 'loaded')
const wanted = acknowledged ? JSON.parse(readFileSync(acknowledged, 'utf8')) : [], applied = new Set()
for (let page = answer; !page.isError && page.structuredContent; ) {
  for (const entry of page.structuredContent.untrusted?.content?.entries ?? []) if (entry.editId && entry.applied !== false) applied.add(entry.editId)
  const cursor = page.structuredContent.nextCursor
  if (!cursor) break
  page = await semio.client.callTool({name: 'history_get', arguments: {artifactRef: 'n1', cursor}}, undefined, {timeout: 600000})
}
const invisible = wanted.filter(id => !applied.has(id))
await semio.close().catch(() => {})
console.log('VERDICT', `reopened in ${seconds} s${answer.isError ? ' with an error' : ''}, ${wanted.length - invisible.length}/${wanted.length} acknowledged edits shown as applied`)
process.exit(answer.isError || invisible.length ? 1 : 0)
