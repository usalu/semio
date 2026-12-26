// 🔁️ Undo twice more on a copy of a workspace whose second undo failed: SOAK_MODELS=… SOAK_CATALOG=… node repro.mjs <workspace> <out> <gateway>
import {cpSync, mkdirSync, rmSync, readFileSync} from 'node:fs'
import {openSemio} from '../mcp-client.mjs'
const [source, out, gateway] = process.argv.slice(2)
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync(process.env.SOAK_MODELS, 'utf8')
rmSync(out, {recursive: true, force: true}); mkdirSync(out, {recursive: true}); cpSync(source, out + '/space', {recursive: true}); rmSync(out + '/space/bridge', {recursive: true, force: true})
const semio = await openSemio(out + '/space', out + '/server.log', {gateway, catalog: process.env.SOAK_CATALOG, startupMs: 120000})
const call = async (name, args) => {
  const answer = await semio.client.callTool({name, arguments: args}, undefined, {timeout: 300000}).catch(error => ({isError: true, content: error.message}))
  let value = answer.structuredContent
  while (name !== 'job_get' && value?.jobHandle && !answer.isError) {
    await new Promise(resume => setTimeout(resume, 2000))
    const job = await call('job_get', {jobHandle: value.jobHandle})
    if (/RUNNING|QUEUED|PENDING/.test(job.value?.status)) continue
    return {value: job.value?.result ?? job.value, error: job.value?.status !== 'SUCCEEDED', text: JSON.stringify(job.value).slice(0, 700)}
  }
  return {value, error: !!answer.isError, text: JSON.stringify(value ?? answer.content).slice(0, 700)}
}
let failed = 0
// the head comes from the proof's own last answer: history_get of a long history does not return in time
const answers = readFileSync(source + '/../calls.jsonl', 'utf8').split('\n').filter(line => line.includes('"name":"action_invoke"'))
let revision = JSON.parse(JSON.parse(answers.at(-1)).answer.match(/"revisionAfter":(\{[^}]*\})/)?.[0] ? '{' + JSON.parse(answers.at(-1)).answer.match(/"revisionAfter":(\{[^}]*\})/)[0] + '}' : '{}').revisionAfter
console.log('head', JSON.stringify(revision))
for (let step = 1; step <= 2; step++) {
  const undo = await call('history_apply', {artifactRef: 'n1', verb: 'undo', expectedRevision: revision})
  console.log('undo', step, undo.error ? 'FAILED ' + undo.text : 'ok cursor ' + undo.value?.after?.cursor)
  if (undo.error) { failed++; break }
  revision = undo.value.after
}
await semio.close()
process.exit(failed || !revision ? 1 : 0)
