// 🔎️ What a fresh gateway reads from a copy of a document folder: the blocks and every history entry. Arguments: as jobs-live.mjs (the folder is read, not removed), then the artifact id.
import {readFileSync} from 'node:fs'
import {openSemio} from './mcp-client.mjs'
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync(process.argv[3], 'utf8')
const folder = process.argv[2], artifactRef = process.argv[6]
const s = await openSemio(folder, folder + '/log-read.txt', {gateway: process.argv[5], catalog: process.argv[4], startupMs: 60000})
const call = async (name, args) => { const r = await s.client.callTool({name, arguments: args}, undefined, {timeout: 600000}); if (r.isError) console.log(name, 'ERR', JSON.stringify(r.structuredContent).slice(0, 400)); return r.structuredContent }
const state = await call('artifact_state', {artifactRef, facets: ['document']})
console.log('blocks', [...(state?.untrusted?.content?.facets?.document?.value?.dsl ?? '').matchAll(/^\s+\w+ id=(\S+)[^\n]*? y=(\S+)/gmu)].map(match => `${match[1].slice(-8)} y=${match[2]}`).join(' | '))
const history = await call('history_get', {artifactRef})
console.log('cursor', history?.cursor, 'canRedo', history?.canRedo, 'alternative', history?.activeAlternativeId, 'filter', history?.commandFilter)
for (const entry of history?.untrusted?.content?.entries ?? []) console.log(' ', entry.entrySeq, entry.editId ?? '-', entry.applied === false ? 'off' : 'on', entry.actionId, entry.opLines?.join(' ').slice(0, 90) ?? '')
for (const alternative of history?.untrusted?.content?.alternatives ?? []) console.log('  alternative', alternative.id, alternative.name, alternative.trunk ? 'trunk' : '')
if (process.argv[7]) {
  const trunk = history.untrusted.content.alternatives.find(alternative => process.argv[7] === 'trunk' ? alternative.trunk : alternative.id === process.argv[7])
  const done = await call('history_apply', {artifactRef, verb: 'switchAlternative', alternativeId: trunk.id, expectedRevision: history.revision})
  const after = await call('artifact_state', {artifactRef, facets: ['document']})
  console.log(`on ${process.argv[7]}: changed`, done?.changed, 'blocks', [...(after?.untrusted?.content?.facets?.document?.value?.dsl ?? '').matchAll(/^\s+\w+ id=(\S+)[^\n]*? y=(\S+)/gmu)].map(match => `${match[1].slice(-8)} y=${match[2]}`).join(' | '))
}
await s.close()
