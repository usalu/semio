// 🔪️ Cancels calls and kills the gateway in the middle of prepare, invoke, undo and save with the real note guest: node kill.mjs <out folder> <gateway>.
import {mkdirSync, rmSync, readFileSync} from 'node:fs'
import {execFileSync} from 'node:child_process'
import {openSemio} from '../mcp-client.mjs'
import {missing} from './acked.mjs'
import {roomy} from './memory.mjs'
let checks = 0
import {leaks} from './escrow.mjs'
process.env.SEMIO_ESCROW_TRACE = '1'

const [out, gateway, form = 'full'] = process.argv.slice(2)
const short = form === 'short'
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync(process.env.SOAK_MODELS, 'utf8')
rmSync(out, {recursive: true, force: true}); mkdirSync(out + '/space', {recursive: true})
const open = () => openSemio(out + '/space', out + '/server.log', {gateway, catalog: process.env.SOAK_CATALOG, startupMs: 180000})
let semio = await open()
const acknowledged = new Map([['n1', []]]), appId = 's.note.note@1/*#editor'
const call = async (name, args, signal) => {
  try {
    const answer = await semio.client.callTool({name, arguments: args}, undefined, {timeout: 400000, signal})
    return {value: answer.structuredContent, error: answer.isError ? JSON.stringify(answer.structuredContent ?? answer.content).slice(0, 300) : null}
  } catch (error) { return {error: String(error.message ?? error).slice(0, 300)} }
}
const prepare = (y, signal) => call('action_prepare', {capabilityId: 'note.s.note.note@1/*#editor.cmd.addBlock', target: {artifactRef: 'n1', pluginId: 'note', appId}, input: {kind: 'text', x: 10, y}}, signal)
const invoke = async (handle, signal) => {
  const answer = await call('action_invoke', {preparedActionHandle: handle}, signal)
  for (const condition of answer.value?.postconditions ?? []) if (condition.startsWith('edit:')) acknowledged.get('n1').push(condition.slice(5))
  return answer
}
const undo = async signal => call('history_apply', {artifactRef: 'n1', verb: 'undo', expectedRevision: (await call('history_get', {artifactRef: 'n1'})).value?.revision}, signal)
let y = 0, failures = 0
const edit = async () => { const prepared = await prepare(y += 20); const done = prepared.value?.preparedHandle ? await invoke(prepared.value.preparedHandle) : prepared; if (done.error) console.log('edit failed', done.error); return done }
const check = async label => {
  if (++checks % 10 === 0) await roomy()
  const after = await edit(), lost = missing(out + '/space', acknowledged)
  if (lost.length || after.error) failures++
  console.log(new Date().toTimeString().slice(0, 8), label, '| acknowledged', acknowledged.get('n1').length, '| lost', lost.length, lost.slice(0, 4).join(' '), after.error ? '| next edit failed' : '')
  if (after.error) { await semio.close().catch(() => {}); semio = await open(); const again = await edit(); console.log(new Date().toTimeString().slice(0, 8), label, '| fresh gateway | lost', missing(out + '/space', acknowledged).length, again.error ? '| edit still fails ' + again.error : '| edit works') }
}
const abort = milliseconds => { const controller = new AbortController(); setTimeout(() => controller.abort('kill run'), milliseconds); return controller.signal }
await call('artifact_create', {artifactId: 'n1', kind: appId})
for (let index = 0; index < (short ? 3 : 5); index++) await edit()
for (const delay of short ? [2000] : [200, 2000, 5000]) { console.log('prepare cancelled at', delay, (await prepare(y += 20, abort(delay))).error); await check(`cancel prepare ${delay}`) }
for (const delay of short ? [1500] : [100, 1500, 3000, 5000]) { const prepared = await prepare(y += 20); if (!prepared.value?.preparedHandle) { console.log('invoke cancel', delay, 'SKIPPED, prepare failed', prepared.error); continue } console.log('invoke cancelled at', delay, (await invoke(prepared.value.preparedHandle, abort(delay))).error); await check(`cancel invoke ${delay}`) }
for (const delay of short ? [200] : [30, 200, 2000]) { console.log('undo cancelled at', delay, (await undo(abort(delay))).error); await check(`cancel undo ${delay}`) }
for (const [phase, delay] of [['prepare', 2000], ['invoke', 500], ...(short ? [] : [['invoke', 2500]]), ['undo', 1500]]) {
  const prepared = phase === 'invoke' ? await prepare(y += 20) : null
  const pending = phase === 'prepare' ? prepare(y += 20) : phase === 'invoke' ? invoke(prepared.value?.preparedHandle) : undo()
  await new Promise(done => setTimeout(done, delay))
  for (const line of execFileSync('ps', ['-axww', '-o', 'pid=,command='], {maxBuffer: 1 << 26}).toString().split('\n')) if (line.includes(out.split('/').slice(-2).join('/') + '/space') && line.includes(' stdio ')) process.kill(parseInt(line), 'SIGKILL')
  await pending; await semio.close().catch(() => {}); semio = await open()
  console.log('killed in', phase, 'after', delay, '| lost', missing(out + '/space', acknowledged).join(' ') || 0)
  await check(`reopen after kill in ${phase}`)
}
await semio.close()
console.log('acknowledged', acknowledged.get('n1').length, 'lost', missing(out + '/space', acknowledged).length, 'failed checks', failures)
const escrow = leaks(out + '/server.log')
console.log('escrow readings', escrow.commands, 'grown', escrow.grown.length, escrow.grown.slice(0, 3).join(' | '))
console.log('VERDICT', `${acknowledged.get('n1').length} acknowledged, ${missing(out + '/space', acknowledged).length} lost, ${failures} failed checks, escrow grown ${escrow.grown.length}`)
process.exit(failures || escrow.grown.length || !escrow.commands ? 1 : 0)
