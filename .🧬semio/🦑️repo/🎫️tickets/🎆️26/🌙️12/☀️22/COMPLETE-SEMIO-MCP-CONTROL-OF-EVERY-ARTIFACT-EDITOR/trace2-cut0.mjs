// 🌱️ A stored note without any edit, for the load trace: node trace2-cut0.mjs <folder> <gateway>
import {mkdirSync, readFileSync} from 'node:fs'
import {openSemio} from './mcp-client.mjs'

const [folder, gateway] = process.argv.slice(2)
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync(process.env.SOAK_MODELS, 'utf8')
mkdirSync(folder, {recursive: true})
const semio = await openSemio(folder, `${folder}.log`, {gateway, catalog: process.env.SOAK_CATALOG, startupMs: 180000})
const answer = await semio.client.callTool({name: 'artifact_create', arguments: {artifactId: 'n1', kind: 's.note.note@1/*#editor'}}, undefined, {timeout: 600000})
console.log(answer.isError ? `ERR ${JSON.stringify(answer.structuredContent).slice(0, 600)}` : 'cut0 created')
await semio.close()
process.exit(answer.isError ? 1 : 0)
