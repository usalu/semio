// 🏷️ LAW over a live gateway: after every case of cases.json the revision and the rows are the same before close and after reopen, every step changes the revision, and a revision another writer overtook by an undo is refused. node law.mjs <folder with a stored note> <out folder> <gateway>; env SOAK_MODELS, SOAK_CATALOG
import {cpSync, mkdirSync, readFileSync, rmSync} from 'node:fs'
import {join} from 'node:path'
import {isDeepStrictEqual} from 'node:util'
import {openSemio} from '../mcp-client.mjs'

const [from, out, gateway] = process.argv.slice(2)
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync(process.env.SOAK_MODELS, 'utf8')
const cases = JSON.parse(readFileSync(new URL('cases.json', import.meta.url), 'utf8'))
const problems = []
let semio, space
const open = async () => semio = await openSemio(space, join(out, 'server.log'), {gateway, catalog: process.env.SOAK_CATALOG, startupMs: 180000})
const call = async (name, args) => {
  const answer = await semio.client.callTool({name, arguments: args}, undefined, {timeout: 2400000})
  return {failed: answer.isError === true, ...answer.structuredContent}
}
const history = async () => {
  const answer = await call('history_get', {artifactRef: 'n1', limit: 100})
  return {revision: answer.revision, rows: (answer.untrusted?.content?.entries ?? []).map(({editId, applied}) => ({editId, applied}))}
}
let keys = 0
const apply = async (verb, expectedRevision) => call('history_apply', {artifactRef: 'n1', verb, expectedRevision, idempotencyKey: `law-${process.pid}-${keys++}`})
const step = async verb => {
  if (verb !== 'edit') return apply(verb, (await history()).revision)
  const prepared = await call('action_prepare', {capabilityId: 'note.s.note.note@1/*#editor.cmd.addBlock', target: {artifactRef: 'n1'}, input: {kind: 'text'}})
  return call('action_invoke', {preparedActionHandle: prepared.preparedHandle, ...(prepared.expectedRevision ? {expectedRevision: prepared.expectedRevision} : {})})
}
const fresh = name => {
  space = join(out, name.replace(/\W+/g, '-'), 'space')
  rmSync(space, {recursive: true, force: true})
  mkdirSync(space, {recursive: true})
  cpSync(join(from, '.semio'), join(space, '.semio'), {recursive: true})
}

rmSync(out, {recursive: true, force: true})
mkdirSync(out, {recursive: true})
for (const {name, steps} of cases) {
  fresh(name)
  await open()
  const seen = [(await history()).revision]
  for (const verb of steps) {
    const answer = await step(verb)
    if (answer.failed) problems.push(`${name}: ${verb} failed: ${JSON.stringify(answer).slice(0, 300)}`)
    const {revision} = await history()
    if (isDeepStrictEqual(revision, seen.at(-1))) problems.push(`${name}: ${verb} left the revision`)
    seen.push(revision)
  }
  const before = await history()
  await semio.close()
  await open()
  const after = await history()
  if (!isDeepStrictEqual(after, before)) problems.push(`${name}: reopening changed ${JSON.stringify(before.revision)} to ${JSON.stringify(after.revision)}${isDeepStrictEqual(after.rows, before.rows) ? '' : ' and the rows'}`)
  await semio.close()
  console.log(`${name}: done`)
}
fresh('two writers')
await open()
const held = (await history()).revision
await semio.close()
await open()
await step('undo')
await semio.close()
await open()
const late = await apply('undo', held)
if (!late.failed) problems.push('two writers: a revision overtaken by an undo was accepted')
await semio.close()
console.log(problems.length ? `FAILED:\n${problems.join('\n')}` : 'ok: every case holds')
process.exit(problems.length ? 1 : 0)
