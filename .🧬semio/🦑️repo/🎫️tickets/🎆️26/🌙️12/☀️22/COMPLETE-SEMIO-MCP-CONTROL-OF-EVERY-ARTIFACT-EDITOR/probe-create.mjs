// 🌱️ artifact_create of one kind on set 1 alone, with the guest profiler and the load trace: seconds, guest turns, instructions and where they went: node probe-create.mjs <plugin> <kind> <models manifest>
import {readFileSync, rmSync, mkdirSync} from 'node:fs'
import {join} from 'node:path'
import {openSemio} from './mcp-client.mjs'

const [plugin, kind, manifest] = process.argv.slice(2)
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync(manifest, 'utf8')
process.env.SEMIO_LOAD_TRACE = '1'
process.env.SEMIO_GUEST_PROFILE = '1'
const out = join(import.meta.dirname, '🗑️generated', 'create', plugin), folder = join(out, 'space'), log = join(out, 'server.log')
rmSync(out, {recursive: true, force: true})
mkdirSync(folder, {recursive: true})
const semio = await openSemio(folder, log, {gateway: '.cache/native-mcp/sets/1/gateway', catalog: '.cache/native-mcp/sets/1/catalog'})
const started = performance.now()
let answer
try { answer = await semio.client.callTool({name: 'artifact_create', arguments: {artifactId: `create-${plugin}`, kind}}, undefined, {timeout: 1800000}) }
catch (error) { answer = {isError: true, structuredContent: {threw: error.message}} }
const seconds = (performance.now() - started) / 1000
await new Promise(done => setTimeout(done, 1000))
const lines = readFileSync(log, 'utf8').split('\n')
const fuel = lines.map(line => /execution fuel spent=Some\((\d+)\)/.exec(line)?.[1]).filter(Boolean).map(Number)
const spent = fuel.reduce((sum, value, at) => sum + (at && value >= fuel[at - 1] ? value - fuel[at - 1] : value), 0)
console.log(`${plugin}: ${seconds.toFixed(1)} s, ${lines.filter(line => / turn t=/.test(line)).length} command turns, ${lines.filter(line => /drive_steps=/.test(line)).length} poll turns, ${spent} instructions by the fuel trace ${answer.isError ? JSON.stringify(answer.structuredContent).slice(0, 900) : 'created'}`)
console.log(lines.findLast(line => line.startsWith('[guest-profile]'))?.slice(0, 1500) ?? 'no guest-profile line')
await semio.close()
process.exit(0)
