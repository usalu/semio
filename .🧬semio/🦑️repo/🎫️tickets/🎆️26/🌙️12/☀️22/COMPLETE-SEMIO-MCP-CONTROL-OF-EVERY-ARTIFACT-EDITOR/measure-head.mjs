// 📌️ A note written by the running build: edits, the head record left behind, then a new gateway opens it. `kill` as sixth argument ends the writer with SIGKILL
// instead of a clean close.
// Arguments: own absolute folder, location.local-test.json, catalog path, gateway binary, number of edits.
import {mkdirSync, rmSync, readFileSync, readdirSync, statSync, cpSync} from 'node:fs'
import {execFileSync} from 'node:child_process'
import {openSemio} from './mcp-client.mjs'
const [out, models, catalog, gateway, count, ending] = process.argv.slice(2)
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync(models, 'utf8')
process.env.SEMIO_LOAD_TRACE = '1'
rmSync(out, {recursive: true, force: true}); mkdirSync(out + '/space', {recursive: true})
const open = async (space, log) => openSemio(space, out + '/' + log, {gateway, catalog, startupMs: 180000})
const listed = space => readdirSync(space + '/.semio', {recursive: true, withFileTypes: true}).filter(entry => entry.isFile()).map(entry => { const path = entry.parentPath + '/' + entry.name, info = statSync(path); return `${path.slice(space.length + 1)} ${info.size} B at ${info.mtime.toTimeString().slice(0, 8)}` })
const timed = async (client, name, args) => {
  const started = Date.now()
  const answer = await client.callTool({name, arguments: args}, undefined, {timeout: 900000})
  console.log(name, ((Date.now() - started) / 1000).toFixed(1) + 's', answer.isError ? 'ERR ' + JSON.stringify(answer.structuredContent ?? answer.content).slice(0, 400) : 'ok', new Date().toTimeString().slice(0, 8))
  return answer.structuredContent
}
const reopen = async (from, name) => {
  cpSync(from + '/.semio', `${out}/${name}/.semio`, {recursive: true})
  const second = await open(`${out}/${name}`, `${name}.log`)
  await timed(second.client, 'history_get', {artifactRef: 'n1'})
  const lines = readFileSync(`${out}/${name}.log`, 'utf8').split('\n')
  console.log(name, 'load lines:', lines.filter(line => /head|snapshot|fold|stamp|replay/i.test(line) && !line.includes('turn-result')).slice(0, 8).map(line => line.slice(0, 300)).join(' | ') || 'none about a head')
  console.log(name, 'last progress:', lines.map(line => line.match(/(?:Ready|Running) \d+\/\d+/)?.[0]).filter(Boolean).at(-1) ?? 'none')
  await second.close().catch(() => {})
}
const first = await open(out + '/space', 'first.log')
await timed(first.client, 'artifact_create', {artifactId: 'n1', kind: 's.note.note@1/*#editor'})
for (let index = 0; index < Number(count); index++) {
  const prepared = await timed(first.client, 'action_prepare', {capabilityId: 'note.s.note.note@1/*#editor.cmd.addBlock', target: {artifactRef: 'n1', pluginId: 'note', appId: 's.note.note@1/*#editor'}, input: {kind: 'text', x: 10, y: 20 + 40 * index}})
  await timed(first.client, 'action_invoke', {preparedActionHandle: prepared.preparedHandle, expectedRevision: prepared.expectedRevision})
}
await new Promise(done => setTimeout(done, 15000))
console.log('files after the edits:\n  ' + listed(out + '/space').join('\n  '))
if (ending === 'kill') execFileSync('pkill', ['-9', '-f', out + '/space'])
else await first.close()
await first.close().catch(() => {})
await new Promise(done => setTimeout(done, 2000))
console.log(`files after the ${ending === 'kill' ? 'kill' : 'close'}:\n  ` + listed(out + '/space').join('\n  '))
await reopen(out + '/space', ending === 'kill' ? 'after-kill' : 'after-close')
process.exit(0)
