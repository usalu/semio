// ⏱️ What one agent call costs on an open note: opens a cut of the stored note, then times UI, state and action calls and splits each by its guest turns.
// node measure-interactions.mjs <folder holding .semio> <out folder> <gateway>   (SOAK_MODELS, SOAK_CATALOG)
import {mkdirSync, rmSync, readFileSync, cpSync, statSync, openSync, readSync, closeSync, writeFileSync} from 'node:fs'
import {openSemio} from './mcp-client.mjs'
const [from, out, gateway] = process.argv.slice(2)
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync(process.env.SOAK_MODELS, 'utf8')
process.env.SEMIO_LOAD_TRACE = '1'
rmSync(out, {recursive: true, force: true}); mkdirSync(out + '/space', {recursive: true}); cpSync(from + '/.semio', out + '/space/.semio', {recursive: true})
const log = out + '/server.log'
const semio = await openSemio(out + '/space', log, {gateway, catalog: process.env.SOAK_CATALOG, startupMs: 180000})
const size = () => { try { return statSync(log).size } catch { return 0 } }
const slice = from => { const length = size() - from, buffer = Buffer.alloc(length), file = openSync(log, 'r'); readSync(file, buffer, 0, length, from); closeSync(file); return buffer.toString() }
const pause = () => new Promise(done => setTimeout(done, 700))
let spent = 0
const call = async (label, name, args) => {
  await pause()
  const mark = size(), started = Date.now()
  let answer
  try { answer = await semio.client.callTool({name, arguments: args}, undefined, {timeout: 600000}) } catch (error) { answer = {isError: true, structuredContent: {error: error.message}} }
  let job = answer.structuredContent?.jobHandle, deferred = !!job
  while (job) {
    await new Promise(done => setTimeout(done, 500))
    const state = await semio.client.callTool({name: 'job_get', arguments: {jobHandle: job}}, undefined, {timeout: 600000})
    if (state.isError || !/running|queued|pending|working/i.test(String(state.structuredContent?.status))) { answer = state.structuredContent?.result?.structuredContent ? state.structuredContent.result : state; job = undefined }
  }
  const seconds = (Date.now() - started) / 1000
  await pause()
  const text = slice(mark)
  writeFileSync(`${out}/trace-${label}.txt`, text)
  const turns = [...text.matchAll(/poll-turn drive_steps=(\d+) .*?execution fuel spent=Some\((\d+)\)/gu)].map(match => ({steps: +match[1], fuel: +match[2]}))
  const before = spent
  if (turns.length) spent = turns.at(-1).fuel
  const fuel = turns.map((turn, index) => turn.fuel - (index ? turns[index - 1].fuel : before)).filter(value => value >= 0)
  console.log(label.padEnd(26), seconds.toFixed(2).padStart(7) + ' s', answer.isError ? 'ERR ' + JSON.stringify(answer.structuredContent ?? answer.content).slice(0, 300) : deferred ? 'ok (job)' : 'ok', '| turns', turns.length, 'steps', turns.reduce((total, turn) => total + turn.steps, 0), 'Mfuel', (fuel.reduce((a, b) => a + b, 0) / 1e6).toFixed(1), 'largest', fuel.sort((a, b) => b - a).slice(0, 3).map(value => (value / 1e6).toFixed(0)).join('/'), '| answer B', JSON.stringify(answer.structuredContent ?? {}).length)
  return answer.structuredContent ?? {}
}
await call('open history_get', 'history_get', {artifactRef: 'n1'})
await call('history_get again', 'history_get', {artifactRef: 'n1'})
for (const k of [1, 2, 3]) await call(`artifact_state ${k}`, 'artifact_state', {artifactRef: 'n1'})
const ui = await call('ui_state', 'ui_state', {includeCommands: true})
writeFileSync(`${out}/ui-state.json`, JSON.stringify(ui, null, 1))
for (const k of [1, 2]) {
  const prepared = await call(`action_prepare ${k}`, 'action_prepare', {capabilityId: 'note.s.note.note@1/*#editor.cmd.addBlock', target: {artifactRef: 'n1', pluginId: 'note', appId: 's.note.note@1/*#editor'}, input: {kind: 'text', x: 10, y: 400 + 40 * k}})
  await call(`action_invoke ${k}`, 'action_invoke', {preparedActionHandle: prepared.preparedHandle, expectedRevision: prepared.expectedRevision})
  await call(`artifact_state after ${k}`, 'artifact_state', {artifactRef: 'n1'})
}
const command = process.env.UI_COMMAND
if (command) for (const k of [1, 2]) await call(`ui_command ${k}`, 'ui_command', {command, arguments: {}})
await semio.close().catch(() => {})
process.exit(0)
