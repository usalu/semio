// ⚖️ What one gateway answers about a stored document, for comparing two gateways: node codec-compare.mjs <out folder> <gateway> <catalog> <models> <app id|-> [folder holding .semio].
// With an app id a new document is created (genesis); with a folder that document is copied and opened. Writes answers.json (times and ids removed) and times.json.
import {mkdirSync, rmSync, readFileSync, writeFileSync, cpSync} from 'node:fs'
import {execFileSync} from 'node:child_process'
import {openSemio} from './mcp-client.mjs'
const [out, gateway, catalog, models, appId, from] = process.argv.slice(2)
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync(models, 'utf8')
rmSync(out, {recursive: true, force: true}); mkdirSync(out + '/space', {recursive: true})
if (from) cpSync(from + '/.semio', out + '/space/.semio', {recursive: true})
const semio = await openSemio(out + '/space', out + '/server.log', {gateway, catalog, startupMs: 180000})
const raw = (name, args) => semio.client.callTool({name, arguments: args}, undefined, {timeout: 900000})
const answers = {}, times = {}
const call = async (label, name, args) => {
  const started = Date.now()
  let answer = await raw(name, args), value = answer.structuredContent, failed = !!answer.isError
  while (value?.jobHandle && (!value.status || /RUNNING|QUEUED|PENDING/i.test(value.status))) {
    await new Promise(done => setTimeout(done, 1000))
    const job = await raw('job_get', {jobHandle: value.jobHandle})
    value = {...job.structuredContent, jobHandle: value.jobHandle}; failed = !!job.isError || /FAILED|CANCEL/i.test(value.status ?? '')
    if (job.isError) break
  }
  times[label] = (Date.now() - started) / 1000
  answers[label] = {failed, value: value?.result?.structuredContent ?? value?.result ?? value ?? answer.content}
  console.log(label, times[label].toFixed(1) + 's', failed ? 'ERR ' + JSON.stringify(answers[label].value).slice(0, 300) : 'ok')
}
if (from) await call('open', 'artifact_open', {artifactId: 'one'})
else await call('create', 'artifact_create', {artifactId: 'one', kind: appId})
await call('history', 'history_get', {artifactRef: 'one'})
if (process.env.COMPARE_CANCEL) {
  const started = Date.now()
  try { const early = await semio.client.callTool({name: 'artifact_state', arguments: {artifactRef: 'one'}}, undefined, {timeout: +process.env.COMPARE_CANCEL}); answers.cancelled = {failed: !!early.isError, value: 'answered before the cancel'} } catch (error) { answers.cancelled = {failed: true, value: String(error.message).slice(0, 200)} }
  times.cancelled = (Date.now() - started) / 1000
  console.log('cancelled after', times.cancelled.toFixed(1) + 's', answers.cancelled.value)
  await call('history-after-cancel', 'history_get', {artifactRef: 'one'})
}
if (process.env.COMPARE_PAUSE) {
  // ⏸️ Holds the gateway past the call's deadline while the codec runs: the print ends on its budget on either gateway.
  const tail = out.split('/').slice(-2).join('/') + '/space'
  const pid = () => execFileSync('ps', ['-axo', 'pid=,command=']).toString().split('\n').find(line => line.includes(' stdio ') && line.includes(tail))?.trim().split(' ')[0]
  const signal = name => { const found = pid(); console.log('signal', name, found ?? 'no gateway found'); if (found) process.kill(+found, 'SIG' + name.slice(1)) }
  // 🔂️ Something on the host resumes a stopped process after a while, so the stop is sent again until the pause is over.
  setTimeout(() => {
    signal('-STOP')
    const found = pid(), holding = setInterval(() => { if (found) process.kill(+found, 'SIGSTOP') }, 250)
    setTimeout(() => { clearInterval(holding); signal('-CONT') }, +process.env.COMPARE_PAUSE)
  }, +(process.env.COMPARE_PAUSE_AT ?? 1500))
}
await call('state', 'artifact_state', {artifactRef: 'one'})
await call('validate', 'artifact_validate', {artifactId: 'one'})
if (process.env.COMPARE_BAD) {
  const source = answers.state?.value?.untrusted?.content?.facets?.document?.value?.json ?? {}
  const first = Object.keys(source)[0]
  const broken = {'bad-type': {...source, [first]: {wrong: true}}, 'bad-member': {...source, unknownMember: 1}, 'bad-shape': [source]}
  for (const [label, initial] of Object.entries(broken)) await call(label, 'artifact_create', {artifactId: label, kind: process.env.COMPARE_BAD, initial})
  await call('history-after-bad', 'history_get', {artifactRef: 'one'})
}
if (!process.env.COMPARE_SHORT) await call('export', 'artifact_export', {artifactId: 'one'})
await call('history-after', 'history_get', {artifactRef: 'one'})
const volatile = /^(jobId|jobHandle|.*(At|Ms|Us|Time|timestamp)|nextCursor|expiresAt|createdAt|updatedAt|observedAt|durationMs|elapsed.*)$/
const clean = x => Array.isArray(x) ? x.map(clean) : x && typeof x === 'object' ? Object.fromEntries(Object.keys(x).filter(key => !volatile.test(key)).sort().map(key => [key, clean(x[key])])) : x
writeFileSync(out + '/answers.json', JSON.stringify(clean(answers), null, 1)); writeFileSync(out + '/times.json', JSON.stringify(times))
await semio.close().catch(() => {})
process.exit(0)
