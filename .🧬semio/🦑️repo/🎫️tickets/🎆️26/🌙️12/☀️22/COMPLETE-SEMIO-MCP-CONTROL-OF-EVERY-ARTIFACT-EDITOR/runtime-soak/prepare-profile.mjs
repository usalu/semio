// ⏱️ One note instance through [edits] edits with the wall-clock window of every call, to slice the gateway trace per call:
// SOAK_MODELS=… SOAK_CATALOG=… node succession-proof.mjs <out folder> <gateway> [edits=120] [undo every=15]
import {mkdirSync, rmSync, readFileSync, appendFileSync, writeFileSync} from 'node:fs'
import {openSemio} from '../mcp-client.mjs'
import {missing} from './acked.mjs'
import {roomy} from './memory.mjs'
process.env.SEMIO_ESCROW_TRACE = '1'
process.env.SEMIO_LOAD_TRACE = '1'
const [out, gateway, edits = '120', every = '15'] = process.argv.slice(2)
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync(process.env.SOAK_MODELS, 'utf8')
rmSync(out, {recursive: true, force: true}); mkdirSync(out + '/space', {recursive: true})
const semio = await openSemio(out + '/space', out + '/server.log', {gateway, catalog: process.env.SOAK_CATALOG, startupMs: 120000})
const call = async (name, args) => {
  const started = performance.now(), from = Date.now()
  let answer
  try { answer = await semio.client.callTool({name, arguments: args}, undefined, {timeout: 200000}) } catch (error) { answer = {isError: true, content: error.message} }
  const seconds = +((performance.now() - started) / 1000).toFixed(1)
  appendFileSync(out + '/calls.jsonl', JSON.stringify({name, from, to: Date.now(), seconds, error: !!answer.isError, answer: JSON.stringify(answer.structuredContent ?? answer.content).slice(0, 600)}) + '\n')
  if (answer.isError) console.log('ERROR', name, seconds, JSON.stringify(answer.structuredContent ?? answer.content).slice(0, 400))
  let value = answer.structuredContent
  if (name !== 'job_get' && value?.jobHandle) {
    let job
    do { await new Promise(resume => setTimeout(resume, 2000)); job = (await call('job_get', {jobHandle: value.jobHandle})).value } while (job && /RUNNING|QUEUED|PENDING/.test(job.status))
    console.log('job of', name, JSON.stringify(job).slice(0, 1500))
    if (!job || job.status !== 'SUCCEEDED') return {seconds, value: job, error: true}
    value = job.result?.structuredContent ?? job.result ?? job
  }
  return {seconds, value, error: !!answer.isError}
}
const appId = 's.note.note@1/*#editor'
const acknowledged = []
let revision, done = 0, undone = 0, stopped = ''
await call('artifact_create', {artifactId: 'n1', kind: appId})
for (let index = 1; index <= +edits && !stopped; index++) {
  if (index % 10 === 0) await roomy()
  const prepared = await call('action_prepare', {capabilityId: process.env.FIXED_SIZE ? 'note.s.note.note@1/*#editor.cmd.setGridSpacing' : 'note.s.note.note@1/*#editor.cmd.addBlock', target: {artifactRef: 'n1', pluginId: 'note', appId}, input: process.env.FIXED_SIZE ? {value: 8 + index % 7} : {kind: 'text', x: 10, y: 20 * index}})
  if (!prepared.value?.preparedHandle) { stopped = `prepare of edit ${index}`; break }
  const invoked = await call('action_invoke', {preparedActionHandle: prepared.value.preparedHandle})
  if (invoked.error) { stopped = `invoke of edit ${index}`; break }
  done++
  revision = invoked.value.revisionAfter ?? revision
  for (const condition of invoked.value.postconditions ?? []) if (condition.startsWith('edit:')) acknowledged.push(condition.slice(5))
  if (index % 5 === 0 || index === 1) console.log('edit', index, 'prepare', prepared.seconds, 'invoke', invoked.seconds)
  if (index % +every === 0) {
    const undo = await call('history_apply', {artifactRef: 'n1', verb: 'undo', expectedRevision: revision})
    if (undo.error) { stopped = `undo after edit ${index}`; break }
    undone++
    revision = undo.value.revisionAfter ?? undo.value.revision ?? revision
    console.log('undo after edit', index, undo.seconds)
  }
}
await semio.close()
const lines = readFileSync(out + '/server.log', 'utf8').split('\n').filter(line => line.includes('[semio-os-mcp] succession '))
for (const line of lines) console.log(line.slice(line.indexOf('succession')))
const renewed = lines.filter(line => line.includes('renewed=Some(true)')).length, refused = lines.filter(line => line.includes('renewed=Some(false)')).length
const lost = missing(out + '/space', new Map([['n1', acknowledged]]))
writeFileSync(out + '/acknowledged.json', JSON.stringify(acknowledged))
console.log('VERDICT', `${done}/${edits} edits acknowledged in one instance, ${undone} undos, ${lost.length} lost, successions renewed ${renewed}, refused ${refused}`, stopped ? `STOPPED at ${stopped}` : '')
process.exit(!stopped && !lost.length ? 0 : 1)
