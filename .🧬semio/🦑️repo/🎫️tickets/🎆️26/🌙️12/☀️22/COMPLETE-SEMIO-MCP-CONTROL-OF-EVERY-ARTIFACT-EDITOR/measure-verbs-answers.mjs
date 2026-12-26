// 🔬️ What one history verb costs on the note model: the gateway's per-turn load trace split by call, written to <folder>/trace-<verb>.txt.
// Arguments: own absolute folder, location.local-test.json, catalog path, gateway binary.
import {mkdirSync, rmSync, readFileSync, writeFileSync, statSync, openSync, readSync, closeSync} from 'node:fs'
import {openSemio} from './mcp-client.mjs'
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync(process.argv[3], 'utf8')
process.env.SEMIO_LOAD_TRACE = '1'
const folder = process.argv[2]; rmSync(folder, {recursive: true, force: true}); mkdirSync(folder, {recursive: true})
const log = folder + '/log.txt'
const s = await openSemio(folder, log, {gateway: process.argv[5], catalog: process.argv[4], startupMs: 60000})
const size = () => { try { return statSync(log).size } catch { return 0 } }
const slice = from => { const length = size() - from, buffer = Buffer.alloc(length), file = openSync(log, 'r'); readSync(file, buffer, 0, length, from); closeSync(file); return buffer.toString() }
const call = async (name, args, label) => {
  await new Promise(done => setTimeout(done, 500))
  const from = size(), started = Date.now()
  let r = await s.client.callTool({name, arguments: args}, undefined, {timeout: 600000})
  // ⏳️ A call that outlives its wait answers with a job handle: the time counted is until the job's own result.
  let job = r.structuredContent?.jobHandle, deferred = !!job, state
  while (job) {
    await new Promise(done => setTimeout(done, 500))
    const answer = await s.client.callTool({name: 'job_get', arguments: {jobHandle: job}}, undefined, {timeout: 600000})
    state = answer.structuredContent
    if (answer.isError || !/running|queued|pending|working/i.test(String(state?.status))) { r = state?.result?.structuredContent ? state.result : answer; job = undefined }
  }
  const seconds = (Date.now() - started) / 1000
  await new Promise(done => setTimeout(done, 500))
  const text = slice(from)
  if (label) {
    writeFileSync(`${folder}/trace-${label}.txt`, text)
    const lines = text.split('\n'), turns = lines.filter(line => line.includes('poll-turn drive_steps='))
    const steps = turns.reduce((total, line) => total + Number(line.match(/drive_steps=(\d+)/u)[1]), 0)
    let before = 0
    const spent = lines.map(line => line.match(/poll-turn .*events=(\d+) event-debug-bytes=(\d+) .*execution fuel spent=Some\((\d+)\)/u)).filter(Boolean).map(match => ({bytes: Number(match[2]), fuel: Number(match[3])}))
    const heavy = spent.map((turn, index) => ({bytes: turn.bytes, fuel: index ? turn.fuel - spent[index - 1].fuel : 0})).filter(turn => turn.fuel > 20e6)
    console.log('  heavy turns (event bytes, Mfuel):', heavy.map(turn => `${turn.bytes}:${(turn.fuel / 1e6).toFixed(0)}`).join(' '), 'call Mfuel', spent.length > 1 ? ((spent.at(-1).fuel - spent[0].fuel) / 1e6).toFixed(0) : '-')
    console.log(label, seconds.toFixed(1) + "s", r.isError ? "ERR " + JSON.stringify({...r.structuredContent, remedy: undefined, summary: undefined}).slice(0, 900) : "ok", deferred ? `deferred, job ${state?.status}` : "answered", "load polls", (text.match(/Running \d+\/\d+/g) ?? []).length, 'poll turns', turns.length, 'drive steps', steps, 'exchanges', lines.filter(line => line.includes('[load-trace] turn t=') && line.includes('settled')).length, 'log lines', lines.length)
  }
  return r.structuredContent
}
await call('artifact_create', {artifactId: 'n1', kind: 's.note.note@1/*#editor'})
const edits = Number(process.argv[6] ?? 2)
for (let index = 0; index < edits; index++) {
  const p = await call('action_prepare', {capabilityId: 'note.s.note.note@1/*#editor.cmd.addBlock', target: {artifactRef: 'n1', pluginId: 'note', appId: 's.note.note@1/*#editor'}, input: {kind: 'text', x: 10, y: 20 + 40 * index}}, index === edits - 1 ? `${edits}-action_prepare` : undefined)
  await call('action_invoke', {preparedActionHandle: p.preparedHandle, expectedRevision: p.expectedRevision}, index === edits - 1 ? `${edits}-action_invoke` : undefined)
}
const head = async label => (await call('history_get', {artifactRef: 'n1'}, label)).revision
await head(`${edits}-history_get`)
await call('history_apply', {artifactRef: 'n1', verb: 'setHistoryCommandFilter', value: 'onlyMutations'}, `${edits}-filter`)
await call('history_apply', {artifactRef: 'n1', verb: 'commitCheckpoint', expectedRevision: await head(), idempotencyKey: 'cp'}, `${edits}-checkpoint`)
await call('history_apply', {artifactRef: 'n1', verb: 'undo', expectedRevision: await head()}, `${edits}-undo`)
await s.close()
