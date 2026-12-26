// 📤️ Which media port of an editor fails to export? Creates one document and exports every port. Arguments: as jobs-live.mjs, then the artifact kind.
import {mkdirSync, rmSync, readFileSync} from 'node:fs'
import {openSemio} from './mcp-client.mjs'
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync(process.argv[3], 'utf8')
const folder = process.argv[2]; rmSync(folder, {recursive: true, force: true}); mkdirSync(folder, {recursive: true})
const s = await openSemio(folder, folder + '/log.txt', {gateway: process.argv[5], catalog: process.argv[4], startupMs: 120000})
const call = async (name, args) => (await s.client.callTool({name, arguments: args}, undefined, {timeout: 600000}))
const report = (label, r) => console.log(label, r.isError ? 'FAIL ' + JSON.stringify(r.structuredContent).slice(0, 900) : 'ok ' + JSON.stringify({...r.structuredContent, untrusted: undefined}).slice(0, 500))
report('create', await call('artifact_create', {artifactId: 'x1', kind: process.argv[6]}))
report('export default', await call('artifact_export', {artifactId: 'x1'}))
for (const format of ['artifact:out', 'vector:out']) report('export ' + format, await call('artifact_export', {artifactId: 'x1', format}))
report('view_get', await call('view_get', {artifactRef: 'x1', locale: 'en'}))
await new Promise(done => setTimeout(done, 3000))
report('export vector:out after a view', await call('artifact_export', {artifactId: 'x1', format: 'vector:out'}))
await s.close()
