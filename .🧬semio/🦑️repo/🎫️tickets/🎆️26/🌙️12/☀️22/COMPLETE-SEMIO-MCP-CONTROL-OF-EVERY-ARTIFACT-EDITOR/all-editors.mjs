// 🧭 Drives the real semio MCP server over stdio and records, for every editor artifact kind, whether it is readable and controllable.
// Usage: node all-editors.mjs [--rerun] [--allow-model-builds] [plugin-or-kind …]   Results: 🗑️generated/G/all-editors.json
import {readFileSync, writeFileSync, existsSync, mkdirSync, renameSync, mkdtempSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {join} from 'node:path'
import {isDeepStrictEqual} from 'node:util'
import {openSemio, repoRoot} from './mcp-client.mjs'
import {publishedPlugins} from './build-models.mjs'

export const STEPS = ['create', 'open', 'state', 'action', 'historyGet', 'undo', 'redo', 'commitCheckpoint', 'createAlternative', 'switchAlternative', 'viewGet', 'viewSelection', 'viewInput', 'inferenceList', 'inferenceGet', 'validate', 'export', 'restartState', 'restartHistory']
const out = join(import.meta.dirname, '🗑️generated', 'G')
mkdirSync(out, {recursive: true})
const resultPath = join(out, 'all-editors.json')
const roster = JSON.parse(readFileSync(join(import.meta.dirname, 'editor-roster.json'), 'utf8'))
const results = existsSync(resultPath) ? JSON.parse(readFileSync(resultPath, 'utf8')) : {kinds: {}}
const rerun = process.argv.includes('--rerun')
const allowModelBuilds = process.argv.includes('--allow-model-builds')
const filter = process.argv.slice(2).filter(value => !value.startsWith('--'))
const callTimeout = 600000
const attemptsPerKind = 6

const save = () => { writeFileSync(`${resultPath}.next`, JSON.stringify(results, null, 1)); renameSync(`${resultPath}.next`, resultPath) }
const clip = (value, size = 900) => { const text = typeof value === 'string' ? value : JSON.stringify(value); return text && text.length > size ? `${text.slice(0, size)}…[+${text.length - size}]` : text }
const audience = item => item.semantics?.audience ?? (item.kind === 'interaction' ? 'input' : item.kind === 'view' && !item.inPalette ? 'chrome' : 'agent')

class ToolFailure extends Error { constructor(tool, detail) { super(`${tool}: ${detail}`) } }
class NotApplicable extends Error {}
class Blocked extends Error {}

function editors(row) {
  const manifest = JSON.parse(readFileSync(join(repoRoot, row.descriptor), 'utf8')).manifest
  return manifest.apps.filter(app => app.role === 'editor' && app.dialect.artifactKind === row.artifactKind)
}

function synthesize(schema) {
  if (!schema) return undefined
  if (schema.default !== undefined) return schema.default
  if (schema.const !== undefined) return schema.const
  if (schema.enum) return schema.enum[0]
  if (schema.anyOf || schema.oneOf) return synthesize((schema.anyOf ?? schema.oneOf)[0])
  switch (Array.isArray(schema.type) ? schema.type[0] : schema.type) {
    case 'string': return 'harness'.padEnd(schema.minLength ?? 0, 'x').slice(0, schema.maxLength ?? 64)
    case 'integer': case 'number': return Math.min(Math.max(1, schema.minimum ?? (schema.exclusiveMinimum ?? 0) + 1), schema.maximum ?? Infinity)
    case 'boolean': return true
    case 'array': return Array.from({length: schema.minItems ?? 0}, () => synthesize(schema.items))
    case 'object': return Object.fromEntries((schema.required ?? []).map(key => [key, synthesize(schema.properties?.[key])]))
    default: return 'harness'
  }
}

/** 🎯 Agent-audience actions and commands of the editor that claim to change the document, most self-contained first. */
function mutationCandidates(row) {
  const rows = []
  for (const app of editors(row)) {
    for (const [list, infix] of [[app.commands ?? [], 'cmd.'], [app.actions ?? [], '']]) {
      for (const item of list) {
        if (audience(item) !== 'agent' || item.kind !== 'mutation' || item.semantics?.effects?.destructive) continue
        const writes = item.semantics?.effects?.writes ?? []
        if (writes.length && !writes.some(value => value.startsWith('artifact'))) continue
        const required = (item.args ?? []).filter(arg => arg.required && arg.default === undefined)
        const referencing = required.filter(arg => ['reference', 'entityId', 'json', 'any'].includes(arg.schema?.kind)).length
        const rank = referencing * 100 + required.length * 10 + (/^(add|create|insert|new|seed|append)/.test(item.id) ? 0 : /^set/.test(item.id) ? 1 : 2) + (/engagement|example|json|import|load/i.test(item.id) ? 50 : 0)
        rows.push({rank, app: app.id, id: item.id, capabilityId: `${row.owningPlugin}.${app.id}.${infix}${item.id}`})
      }
    }
  }
  return rows.sort((a, b) => a.rank - b.rank)
}

function connection(folder, logPath) {
  let semio
  return {
    async open() { semio = await openSemio(folder, logPath) },
    async close() { try { await semio?.close() } finally { semio = undefined } },
    has: name => semio.tools.has(name),
    async call(name, args) {
      if (!semio.tools.has(name)) throw new ToolFailure(name, 'tool not published by the server')
      let answer
      try { answer = await semio.client.callTool({name, arguments: args}, undefined, {timeout: callTimeout, resetTimeoutOnProgress: true, onprogress: () => {}}) }
      catch (error) {
        if (/closed|not connected/i.test(error.message)) { await this.close().catch(() => {}); await this.open() }
        throw new ToolFailure(name, clip(error.message))
      }
      if (answer.isError) throw new ToolFailure(name, clip(answer.structuredContent ?? answer.content))
      return answer.structuredContent ?? {}
    },
  }
}

const stamp = async (server, artifactId) => (await server.call('artifact_snapshot', {artifactId})).contentStamp?.contentSha256

/** 🧩️ All facets of `artifact_state`, every page joined. */
async function readState(server, artifactId) {
  const facets = {}
  let cursor
  do {
    const page = await server.call('artifact_state', {artifactRef: artifactId, ...(cursor ? {cursor} : {})})
    Object.assign(facets, page.untrusted?.content?.facets)
    cursor = page.nextCursor
  } while (cursor)
  return facets
}

/** 🕰️ The whole history of `history_get`, every page joined. */
async function readHistory(server, artifactId) {
  const content = {entries: [], checkpoints: [], alternatives: []}
  let cursor, head
  do {
    head = await server.call('history_get', {artifactRef: artifactId, ...(cursor ? {cursor} : {})})
    for (const key of Object.keys(content)) for (const item of head.untrusted?.content?.[key] ?? []) if (!content[key].some(value => isDeepStrictEqual(value, item))) content[key].push(item)
    cursor = head.nextCursor
  } while (cursor)
  return {entries: content.entries.map(entry => [entry.editId, entry.applied]), checkpoints: content.checkpoints, alternatives: content.alternatives, activeAlternativeId: head.activeAlternativeId ?? null, currentCheckpointId: head.currentCheckpointId ?? null}
}

/** 🔬️ The facets that must survive a restart; selection and presence are session-local. */
const persistent = facets => Object.fromEntries(Object.entries(facets).filter(([name]) => !['presence', 'interaction'].includes(name)))

async function step(record, name, needs, body) {
  const started = Date.now()
  let entry
  try {
    const failed = needs.find(([ok]) => !ok)
    if (failed) throw new Blocked(failed[1])
    entry = {status: 'pass', detail: clip(await body() ?? '')}
  } catch (error) {
    entry = {status: error instanceof NotApplicable ? 'n/a' : error instanceof Blocked ? 'blocked' : 'fail', detail: clip(error.message, 1800)}
  }
  entry.seconds = Math.round((Date.now() - started) / 100) / 10
  record.steps[name] = entry
  save()
  console.log(`  ${record.kind} ${name}: ${entry.status}${entry.status === 'pass' ? '' : ` ${clip(entry.detail, 200)}`}`)
  return entry.status === 'pass'
}

/** 🚧 A missing tool is a fail of its step even when an earlier step already stops the journey. */
function needTool(server, tool, needs) {
  return server.has(tool) ? needs : []
}

async function journey(server, row, record) {
  const artifactId = record.artifactId
  const tool = (name, needs, toolName, body) => step(record, name, needTool(server, toolName, needs), async () => { if (!server.has(toolName)) throw new ToolFailure(toolName, 'tool not published by the server'); return body() })
  const apps = editors(row)

  const created = await step(record, 'create', [], async () => {
    const declared = apps.flatMap(app => app.artifactKinds ?? []).filter(kind => kind.id === row.artifactKind)
    const spellings = [...new Set([apps[0]?.id, row.artifactKind, ...declared.flatMap(kind => [kind.schema, kind.sourceFormat])].filter(Boolean))]
    const errors = []
    for (const kind of spellings) {
      try {
        await server.call('artifact_create', {artifactId, kind})
        record.kindSpelling = kind
        return `kind=${kind}${errors.length ? ` (rejected: ${errors.join(' ; ')})` : ''}`
      } catch (error) {
        errors.push(`${kind} → ${clip(error.message, 500)}`)
        if (!/INPUT_INVALID/.test(error.message)) break
      }
    }
    throw new Error(errors.join(' ; '))
  })
  const exists = [created, 'not run: artifact_create failed']
  const opened = await tool('open', [exists], 'artifact_open', async () => { const result = await server.call('artifact_open', {artifactId}); return `${result.kind} ${result.sizeBytes} bytes` })
  const ready = [opened, created ? 'not run: artifact_open failed' : exists[1]]

  await tool('state', [ready], 'artifact_state', async () => {
    const facets = await readState(server, artifactId)
    const names = Object.keys(facets)
    const missing = ['document', 'config', 'windowConfigs', 'interaction', 'children', 'conflicts', 'presence'].filter(name => !names.includes(name))
    const unavailable = Object.entries(facets).filter(([, facet]) => !facet.available).map(([name, facet]) => `${name}: ${facet.reason?.code} ${facet.reason?.message?.en}`)
    record.unavailableFacets = unavailable
    if (missing.length) throw new Error(`facets not answered: ${missing.join(', ')}`)
    if (!facets.document.available) throw new Error(`document unavailable: ${clip(facets.document.reason)}`)
    return `available ${names.filter(name => facets[name].available).join(',')}${unavailable.length ? ` ; unavailable ${unavailable.join(' ; ')}` : ''}`
  })

  let before, after
  const acted = await tool('action', [ready], 'action_prepare', async () => {
    const candidates = mutationCandidates(row)
    if (!candidates.length) throw new NotApplicable('the editor declares no non-destructive agent mutation')
    before = await stamp(server, artifactId)
    const errors = []
    for (const candidate of candidates.slice(0, attemptsPerKind)) {
      try {
        const definition = await server.call('capabilities_describe', {capabilityId: candidate.capabilityId})
        const input = synthesize({...definition.inputSchema, type: 'object', default: undefined})
        const prepared = await server.call('action_prepare', {capabilityId: candidate.capabilityId, target: {artifactRef: artifactId, pluginId: row.owningPlugin, appId: candidate.app}, input})
        const invoked = await server.call('action_invoke', {preparedActionHandle: prepared.preparedHandle, expectedRevision: prepared.expectedRevision})
        after = await stamp(server, artifactId)
        if (after === before) throw new Error(`invoke ${invoked.status} but the content stamp did not change`)
        record.action = {capabilityId: candidate.capabilityId, input, undoToken: invoked.undoToken, editId: invoked.postconditions?.find(value => value.startsWith('edit:'))?.slice(5)}
        return `${candidate.id} ${clip(input, 200)}${errors.length ? ` (after ${errors.length} rejected: ${clip(errors.join(' ; '), 500)})` : ''}`
      } catch (error) { errors.push(`${candidate.id} → ${clip(error.message, 350)}`) }
    }
    throw new Error(`no candidate of ${candidates.length} changed the document: ${errors.join(' ; ')}`)
  })
  const edited = [acted, ready[0] ? 'not run: no action changed the document' : ready[1]]

  const history = () => readHistory(server, artifactId)
  const apply = async (verb, args = {}) => {
    const result = await server.call('history_apply', {artifactRef: artifactId, verb, ...args})
    if (result.changed !== true) throw new Error(`${verb} changed nothing: ${clip(result.reason ?? result)}`)
    return result
  }
  await tool('historyGet', [edited], 'history_get', async () => {
    const facts = await history()
    const hit = facts.entries.find(([editId]) => editId === record.action.editId)
    if (!hit) throw new Error(`the edit ${record.action.editId} of the action is not listed: ${clip(facts.entries)}`)
    return `${facts.entries.length} entries, action edit listed applied=${hit[1]}`
  })
  const undone = await tool('undo', [edited], 'history_apply', async () => {
    await apply('undo')
    const now = await stamp(server, artifactId)
    if (now !== before) throw new Error(`content stamp after undo ${now} differs from before the action ${before}`)
  })
  await tool('redo', [edited, [undone, 'not run: undo failed']], 'history_apply', async () => {
    await apply('redo')
    const now = await stamp(server, artifactId)
    if (now !== after) throw new Error(`content stamp after redo ${now} differs from after the action ${after}`)
  })
  await tool('commitCheckpoint', [edited], 'history_apply', async () => clip((await apply('commitCheckpoint', {message: 'harness checkpoint'})).head, 200))
  let base
  const branched = await tool('createAlternative', [ready], 'history_apply', async () => {
    if (server.has('history_get')) base = (await history()).activeAlternativeId
    return clip((await apply('createAlternative', {name: 'harness-alternative'})).head, 200)
  })
  await tool('switchAlternative', [ready, [branched, 'not run: createAlternative failed']], 'history_apply', async () => {
    const facts = await history()
    const target = base ?? facts.alternatives.map(alternative => alternative.id ?? alternative.alternativeId).find(id => id !== facts.activeAlternativeId)
    if (!target) throw new Error(`no other alternative to switch to: ${clip(facts)}`)
    await apply('switchAlternative', {alternativeId: target})
    const now = (await history()).activeAlternativeId
    if (now !== target) throw new Error(`active alternative is ${now}, expected ${target}`)
  })

  const viewTarget = {artifactRef: artifactId, locale: 'en'}
  const view = facets => server.call('view_get', {...viewTarget, facets})
  const verbs = async () => {
    const items = []
    let cursor
    do {
      const page = (await server.call('view_get', {...viewTarget, facets: ['verbs'], limit: 200, ...(cursor ? {cursor} : {})})).verbs
      items.push(...page.items)
      cursor = page.nextCursor
    } while (cursor)
    return items
  }
  const selection = async () => (await view(['selection'])).untrusted?.content?.selection
  await tool('viewGet', [ready], 'view_get', async () => {
    const report = await server.call('view_get', viewTarget)
    const content = report.untrusted?.content ?? {}
    const unavailable = Object.entries(content).filter(([, facet]) => facet.status !== 'available').map(([name, facet]) => `${name}: ${facet.code}`)
    if (content.selection?.status !== 'available') throw new Error(`selection facet unavailable: ${clip(content.selection)}`)
    return `mode=${report.mode} window=${report.activeWindow?.windowKindId} verbs=${report.verbs?.total} unavailable=[${unavailable.join(', ')}]`
  })
  const run = async verb => {
    const result = await server.call('view_apply', {...viewTarget, verbId: verb.verbId, input: synthesize({...verb.inputSchema, type: 'object', default: undefined})})
    if (result.invocation?.status !== 'SUCCEEDED') throw new Error(`invocation ${clip(result.invocation)}`)
    return result
  }
  await tool('viewSelection', [ready], 'view_apply', async () => {
    const list = await verbs()
    const select = list.find(verb => /(^|\.)selectAll$/.test(verb.verbId)) ?? list.find(verb => /select/i.test(verb.verbId) && !(verb.inputSchema.required ?? []).length)
    if (!select) throw new NotApplicable('the view session offers no selection verb')
    const earlier = await selection()
    await run(select)
    const later = await selection()
    if (later?.status !== 'available') throw new Error(`selection unreadable after ${select.verbId}: ${clip(later)}`)
    return `${select.verbId}: selection ${isDeepStrictEqual(earlier, later) ? 'unchanged' : 'changed'} ${clip(later.value, 300)}`
  })
  await tool('viewInput', [ready], 'view_apply', async () => {
    const usable = (await verbs()).filter(verb => verb.audience === 'input' && !/selectAll$/.test(verb.verbId) && !(verb.inputSchema.required ?? []).length)
    const verb = usable.find(value => /clearSelection$/.test(value.verbId)) ?? usable[0]
    if (!verb) throw new NotApplicable('no input-audience verb without required arguments')
    const result = await run(verb)
    return `${verb.verbId} audience=${result.audience}`
  })

  let declared
  const listed = await tool('inferenceList', [ready], 'inference_list', async () => {
    declared = []
    let cursor
    do { const page = await server.call('inference_list', {artifactId, limit: 100, ...(cursor ? {cursor} : {})}); declared.push(...page.declared ?? []); cursor = page.nextCursor } while (cursor)
    record.inferences = declared.map(item => item.inferenceSchema ?? item.schema ?? item.id)
    return `${declared.length} declared: ${record.inferences.join(', ')}`
  })
  await tool('inferenceGet', [ready, [listed, 'not run: inference_list failed']], 'inference_get', async () => {
    if (!record.inferences.length) throw new NotApplicable('the kind declares no inference')
    record.inferenceResults = {}
    for (const inferenceSchema of record.inferences) {
      try {
        let result = await server.call('inference_get', {artifactId, inferenceSchema})
        const handle = result.jobHandle
        while (handle && ['QUEUED', 'RUNNING', 'PENDING'].includes(result.status)) { await new Promise(done => setTimeout(done, 1000)); result = await server.call('job_get', {jobHandle: handle}) }
        if (['FAILED', 'CANCELLED'].includes(result.status)) throw new Error(clip(result))
        record.inferenceResults[inferenceSchema] = {status: 'pass', detail: clip(result, 300)}
      } catch (error) { record.inferenceResults[inferenceSchema] = {status: 'fail', detail: clip(error.message)} }
    }
    const failed = Object.entries(record.inferenceResults).filter(([, value]) => value.status === 'fail')
    if (failed.length) throw new Error(`${failed.length}/${record.inferences.length} failed: ${failed.map(([schema, value]) => `${schema} → ${clip(value.detail, 400)}`).join(' ; ')}`)
    return `${record.inferences.length} inferences answered`
  })

  await tool('validate', [ready], 'artifact_validate', async () => { const result = await server.call('artifact_validate', {artifactId}); if (result.valid !== true) throw new Error(clip(result)) })
  await tool('export', [ready], 'artifact_export', async () => {
    const result = await server.call('artifact_export', {artifactId})
    if (!(result.contentBytes > 0)) throw new Error(clip(result))
    return `${result.format} ${result.contentBytes} bytes`
  })

  if (ready[0]) {
    record.final = {}
    for (const [key, toolName, read] of [['stamp', 'artifact_snapshot', () => stamp(server, artifactId)], ['state', 'artifact_state', () => readState(server, artifactId)], ['history', 'history_get', history]]) {
      if (server.has(toolName)) await read().then(value => { record.final[key] = value }, error => { record.final[`${key}Error`] = clip(error.message) })
    }
  }
}

async function restarted(server, record) {
  const artifactId = record.artifactId
  const existed = [record.steps.open?.status === 'pass', 'not run: the artifact was never opened']
  let persisted = ''
  if (existed[0]) {
    try {
      await server.call('artifact_open', {artifactId})
      persisted = `snapshot stamp ${await stamp(server, artifactId) === record.final?.stamp ? 'unchanged' : 'CHANGED'} after restart`
    } catch (error) { persisted = `reopen after restart failed: ${clip(error.message, 400)}` }
  }
  for (const [name, toolName, key, read] of [
    ['restartState', 'artifact_state', 'state', async () => persistent(await readState(server, artifactId))],
    ['restartHistory', 'history_get', 'history', () => readHistory(server, artifactId)],
  ]) {
    await step(record, name, needTool(server, toolName, [existed]), async () => {
      if (!server.has(toolName)) throw new ToolFailure(toolName, `tool not published by the server${persisted ? ` (${persisted})` : ''}`)
      if (!record.final?.[key]) throw new Error(`no ${key} was read before the restart: ${record.final?.[`${key}Error`]}`)
      const expected = key === 'state' ? persistent(record.final[key]) : record.final[key]
      const now = await read()
      if (!isDeepStrictEqual(now, expected)) throw new Error(`${key} differs after restart: ${clip(expected, 500)} → ${clip(now, 500)}`)
      return persisted
    })
  }
}

const wanted = row => !filter.length || filter.includes(row.owningPlugin) || filter.includes(row.artifactKind)
const groups = Map.groupBy(roster.artifactKinds.filter(wanted).filter(row => rerun || !results.kinds[row.artifactKind]?.done), row => row.owningPlugin)
for (const [plugin, rows] of groups) {
  console.log(`== ${plugin} (${rows.length} kinds)`)
  if (!allowModelBuilds && !publishedPlugins().has(plugin)) {
    for (const row of rows) results.kinds[row.artifactKind] = {kind: row.artifactKind, plugin, at: new Date().toISOString(), done: false, steps: Object.fromEntries(STEPS.map(name => [name, {status: 'blocked', detail: `not run: no published component model for plugin ${plugin} (artifact_create would start an unplanned build)`}]))}
    save()
    continue
  }
  const folder = mkdtempSync(join(tmpdir(), `semio-editors-${plugin}-`))
  const records = rows.map((row, index) => results.kinds[row.artifactKind] = {kind: row.artifactKind, plugin, artifactId: `harness-${plugin}-${index}`, folder, at: new Date().toISOString(), steps: {}})
  const server = connection(folder, join(out, `server-${plugin}.log`))
  try {
    await server.open()
    for (const [index, row] of rows.entries()) await journey(server, row, records[index]).catch(error => { records[index].crash = clip(error.stack, 1500) })
    await server.close()
    await server.open()
    for (const record of records) { await restarted(server, record); record.done = true; delete record.final; save() }
  } catch (error) {
    for (const record of records) for (const name of STEPS) record.steps[name] ??= {status: 'fail', detail: `server session failed: ${clip(error.message, 600)}`}
    console.log(`session failed for ${plugin}: ${error.message}`)
  } finally {
    await server.close().catch(() => {})
    save()
  }
}
console.log('HARNESS DONE')
process.exit(0)
