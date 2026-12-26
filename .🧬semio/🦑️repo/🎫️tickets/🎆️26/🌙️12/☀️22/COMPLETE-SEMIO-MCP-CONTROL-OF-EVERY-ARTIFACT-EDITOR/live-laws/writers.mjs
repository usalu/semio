// ✍️ LAW: writers of one document at the same time never lose an edit: two edits prepared on one revision, and two gateways on one folder. Either both edits are there or one was refused with a reason; both see the same history; an undo takes only its writer's edit. node writers.mjs <gateway>
import {isDeepStrictEqual} from 'node:util'
import {id, open, problems, throwaway, verdict} from './note.mjs'

const refusedWell = answer => answer.failed && answer.code && answer.code !== 'INTERNAL' && answer.message?.length > 20
const judge = (label, answers, before, after) => {
  const accepted = answers.filter(answer => !answer.failed).length
  for (const answer of answers) if (answer.failed && !refusedWell(answer)) problems.push(`${label}: a refusal without code and reason: ${JSON.stringify(answer).slice(0, 200)}`)
  if (after.length !== before.length + accepted) problems.push(`${label}: ${accepted} edits acknowledged, ${after.length - before.length} in the document`)
  console.log(`${label}: ${accepted} of ${answers.length} accepted${answers.filter(answer => answer.failed).map(answer => `, ${answer.code}: ${answer.message}`).join('')}`)
}

{
  const semio = await open(throwaway(), 'one')
  await semio.call('artifact_create', {artifactId: id, kind: 's.note.note'})
  await semio.call('artifact_open', {artifactId: id})
  const before = await semio.blocks()
  const prepared = [await semio.prepare('addBlock', {kind: 'text'}), await semio.prepare('addBlock', {kind: 'text'})]
  judge('two edits on one revision', await Promise.all(prepared.map(semio.invoke)), before, await semio.blocks())
  await semio.close()
}
{
  const folder = throwaway()
  const first = await open(folder, 'first')
  await first.call('artifact_create', {artifactId: id, kind: 's.note.note'})
  await first.call('artifact_open', {artifactId: id})
  const second = await open(folder, 'second')
  await second.call('artifact_open', {artifactId: id})
  const before = await first.blocks()
  const prepared = [await first.prepare('addBlock', {kind: 'text'}), await second.prepare('addBlock', {kind: 'text'})]
  const answers = await Promise.all([first.invoke(prepared[0]), second.invoke(prepared[1])])
  await first.close()
  await second.close()
  const third = await open(folder, 'third')
  await third.call('artifact_open', {artifactId: id})
  judge('two gateways on one folder', answers, before, await third.blocks())
  const stored = await third.history()
  await third.close()
  const writers = [await open(folder, 'fourth'), await open(folder, 'fifth')]
  for (const writer of writers) await writer.call('artifact_open', {artifactId: id})
  const seen = [await writers[0].history(), await writers[1].history()]
  if (!isDeepStrictEqual(seen[0], seen[1]) || !isDeepStrictEqual(seen[0], stored)) problems.push('two gateways: the histories differ')
  const held = await writers[0].blocks()
  const undone = await writers[0].call('history_apply', {artifactRef: id, verb: 'undo', expectedRevision: seen[0].revision, idempotencyKey: `writers-${process.pid}`})
  const left = await writers[0].blocks()
  if (!undone.failed && held.length - left.length > 1) problems.push(`two gateways: one undo took ${held.length - left.length} edits`)
  console.log(`undo by a new session: ${undone.failed ? undone.code : `${held.length - left.length} edit taken back`}`)
  for (const writer of writers) await writer.close()
}
{
  const folder = throwaway()
  const first = await open(folder, 'sixth')
  await first.call('artifact_create', {artifactId: id, kind: 's.note.note'})
  await first.call('artifact_open', {artifactId: id})
  const second = await open(folder, 'seventh')
  await second.call('artifact_open', {artifactId: id})
  const before = await first.blocks()
  const answers = []
  for (const writer of [first, second, first, second]) answers.push(await writer.invoke(await writer.prepare('addBlock', {kind: 'text'})))
  await first.close()
  await second.close()
  const third = await open(folder, 'eighth')
  await third.call('artifact_open', {artifactId: id})
  judge('two gateways taking turns', answers, before, await third.blocks())
  await third.close()
}
verdict()
