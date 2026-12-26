// 🪤️ One `addLayer` on a fresh drawing, printing the whole answer (a guest trap names function and callers):
// node trap/probe.mjs <gateway> [location manifest]
import {readFileSync, rmSync, mkdirSync} from 'node:fs'
import {join} from 'node:path'
import {openSemio} from '../mcp-client.mjs'

const [gateway, models = '.cache/native-mcp/local-models/draw/location.local-test.json'] = process.argv.slice(2)
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync(models, 'utf8')
const folder = join(import.meta.dirname, '..', '🗑️generated', 'trap')
rmSync(folder, {recursive: true, force: true})
mkdirSync(folder, {recursive: true})
const semio = await openSemio(folder, join(folder, 'server.log'), {gateway, catalog: '.cache/native-mcp/src/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated'})
const call = async (name, args) => {
  const started = Date.now()
  const answer = (await semio.client.callTool({name, arguments: args}, undefined, {timeout: 900000})).structuredContent
  console.log(`${name} ${Math.round((Date.now() - started) / 1000)} s ${JSON.stringify(answer).slice(0, name === 'action_prepare' ? 6000 : 200)}`)
  return answer
}
await call('artifact_create', {artifactId: 'trap-1', kind: 's.draw.drawing'})
await call('action_prepare', {capabilityId: 'draw.s.draw.drawing@1/*#editor.cmd.addLayer', target: {artifactRef: 'trap-1'}, input: {kind: 'shape:rect'}})
await semio.close()
process.exit(0)
