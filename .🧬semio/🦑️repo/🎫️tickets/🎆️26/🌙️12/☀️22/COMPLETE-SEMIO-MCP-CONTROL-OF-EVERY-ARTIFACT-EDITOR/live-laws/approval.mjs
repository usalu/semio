// 🙋️ Hand-started test only, never part of all-editors or live-final: the product's approval flow on documents this run made itself in its own temporary folder: a destructive action runs after "yes", is refused with a reason after "no" and after silence, and is never done silently for a client that cannot be asked. This is the one client of the ticket that answers an approval request; no configuration a person uses starts it. node approval.mjs <gateway>
import {id, open, problems, throwaway, verdict} from './note.mjs'

const answering = reply => ({capabilities: {elicitation: {}}, requests: {'elicitation/create': params => (console.log(`  asked: ${params.message.slice(0, 160)}`), asked++, reply)}})
let asked = 0
const cases = [
  {name: 'yes', client: answering({action: 'accept', content: {approve: true}}), done: true},
  {name: 'no', client: answering({action: 'decline'}), done: false},
  {name: 'silence', client: answering(undefined), done: false},
  {name: 'a client that cannot be asked', client: undefined, done: false},
]
for (const {name, client, done} of cases) {
  const semio = await open(throwaway(), 'approval', client)
  await semio.call('artifact_create', {artifactId: id, kind: 's.note.note'})
  await semio.call('artifact_open', {artifactId: id})
  await semio.invoke(await semio.prepare('addBlock', {kind: 'text'}))
  const before = await semio.blocks()
  const earlier = asked
  const {inputSchema} = await semio.call('capabilities_describe', {capabilityId: 'note.s.note.note@1/*#editor.cmd.deleteBlock'})
  const key = inputSchema?.required?.[0] ?? Object.keys(inputSchema?.properties ?? {})[0]
  const answer = await semio.invoke(await semio.prepare('deleteBlock', {[key]: before.at(-1)}))
  const after = await semio.blocks()
  const gone = after.length === before.length - 1
  if (!before.length) problems.push(`${name}: there is no block to delete`)
  if (done && !gone) problems.push(`${name}: approved, but not done: ${JSON.stringify(answer).slice(0, 300)}`)
  if (!done && after.length !== before.length) problems.push(`${name}: done without an approval`)
  if (!done && !(answer.failed ? answer.message?.length > 20 : /APPROVAL/.test(answer.status))) problems.push(`${name}: not refused with a reason: ${JSON.stringify(answer).slice(0, 300)}`)
  if (client && asked === earlier) problems.push(`${name}: the client was never asked`)
  console.log(`${name}: ${gone ? 'done' : `not done (${answer.code ?? answer.status}: ${String(answer.message).slice(0, 300)})`}`)
  await semio.close()
}
verdict()
