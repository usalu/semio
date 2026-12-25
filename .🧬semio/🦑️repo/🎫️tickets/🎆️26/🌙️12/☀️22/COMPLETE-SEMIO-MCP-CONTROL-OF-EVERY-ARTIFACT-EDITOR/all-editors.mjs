// 🧭 Live run over the real semio MCP server: per editor artifact kind, one recorded pass / fail / n/a per check over every tool family.
// Usage: node all-editors.mjs --gateway .cache/native-mcp/t/debug/semio-os-mcp [--catalog <dir>] [--models <location manifest of native-models.mjs local>] [--timeout <seconds>] [--attempts <n>] [--rerun | --failed] [--only <check,…>] [--dry-run <schemas.json>] [plugin-or-kind …]
// Every check records its seconds and each call of it; a call the server ended with BUDGET_EXCEEDED makes the check `budget`, never `fail`.
// A call that waits for a human (APPROVAL_REQUIRED) makes the check `approval`, neither pass nor fail. The harness declares no elicitation capability and calls no approval tool: it never approves itself.
// A full run resumes per check; naming kinds (or --failed) runs those kinds afresh. Results: 🗑️generated/G/live/<kind>.json and table.md.
import {readFileSync, writeFileSync, existsSync, mkdirSync, renameSync, rmSync, readdirSync} from 'node:fs'
import {join} from 'node:path'
import {isDeepStrictEqual, parseArgs} from 'node:util'
import {ResourceUpdatedNotificationSchema} from './mcp-stdio.mjs'
import {publishedSchema} from './published-schema.mjs'
import {openSemio, repoRoot} from './mcp-client.mjs'

const {values: options, positionals: filter} = parseArgs({allowPositionals: true, options: {gateway: {type: 'string'}, catalog: {type: 'string'}, timeout: {type: 'string', default: '120'}, rerun: {type: 'boolean'}, resume: {type: 'boolean'}, out: {type: 'string'}, failed: {type: 'boolean'}, attempts: {type: 'string', default: '12'}, 'dry-run': {type: 'string'}, models: {type: 'string'}, only: {type: 'string'}}})
if (options.models) process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync(options.models, 'utf8')
const callMs = Number(options.timeout) * 1000
const out = join(import.meta.dirname, '🗑️generated', 'G', options.out ?? (options['dry-run'] ? 'live-dry' : options.only ? 'live-only' : 'live'))
const roster = JSON.parse(readFileSync(join(import.meta.dirname, 'editor-roster.json'), 'utf8'))
// seconds a person or agent waits at most (proposal of final-live-test.md); the first open of a plugin includes its codec start
const timeLimits = {artifact_create: 10, artifact_open: 10, artifact_state: 2, artifact_snapshot: 2, history_get: 10, view_get: 2, capabilities_search: 2, capabilities_describe: 2, action_prepare: 3, action_invoke: 3, history_apply: 5, artifact_export: 10, artifact_validate: 5}
const seeds = JSON.parse(readFileSync(join(import.meta.dirname, 'seeds.json'), 'utf8'))
/** 🧺️ The first list of a document's JSON, breadth first, as its JSON pointer and its items. */
const firstList = document => {
  const queue = [['', document]]
  while (queue.length) {
    const [path, value] = queue.shift()
    if (Array.isArray(value)) return {path, items: value}
    if (value && typeof value === 'object') queue.push(...Object.entries(value).map(([key, child]) => [`${path}/${key.replace(/~/g, '~0').replace(/\//g, '~1')}`, child]))
  }
}
const facetNames = ['document', 'config', 'windowConfigs', 'interaction', 'children', 'conflicts', 'presence']
const checkNames = ['unknown-id', 'clipboard', 'history-edit', 'tool-runs', 'durability', 'durability-end', 'create', 'open', 'snapshot', 'document-json', 'document-dsl', 'schema', 'config', 'windowConfigs', 'children', 'conflicts', 'draft', 'windows', 'selection', 'camera', 'subscription', 'ui-state', 'ui-command', 'ui-surface', 'context', 'conversation', 'job', 'capabilities', 'action', 'action-cancel', 'transaction', 'undo-token', 'history-get', 'undo', 'redo', 'checkpoint', 'alternative', 'checkout', 'history-filter', 'revert', 'restore', 'conflict-resolve', 'inferences', 'inference-job', 'export', 'import', 'validate', 'reopen', 'actions', 'seed', 'refusal', 'approval', 'stable-revision', 'time-limits', 'valid-arguments', 'every-window', 'typed']
const schemaPath = join(repoRoot, '🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧬️schema/🔣️.json')
const historyActions = /^(undo|redo|commitCheckpoint|createAlternative|switchAlternative|checkoutCheckpoint|revertToCommand|historyEdit|exportArtifactDocument|importArtifactDocument|recordTutorial)/
const reservedActions = /^(undo|redo|copy|cut|paste|commitCheckpoint|createAlternative|switchAlternative|checkoutCheckpoint|revertToCommand|historyEdit\w*)$/
const noHandler = /unhandled|command\.unsupported|no handler|not handled|unknown action|declared verbs|declares no action/i
const lost = ['TIMEOUT', 'SERVER_DIED', 'UNRESPONSIVE', 'TOOL_MISSING', 'PROTOCOL', 'UNTYPED']
const broken = [...lost, 'INTERNAL', 'PLUGIN_UNAVAILABLE', 'COMPENSATION_FAILED']
const overBudget = text => /BUDGET_EXCEEDED/.test(text)
const needsHuman = value => /APPROVAL_REQUIRED|AWAITING_APPROVAL/.test(String(value))
const humanNeeded = message => Object.assign(new Error(message), {approval: true})
// --only runs the named checks after create and open (into live-only, leaving the full results alone); checks that need an edit also run `action`
const only = options.only ? new Set(['create', 'open', 'action', ...options.only.split(',')]) : undefined
const spatial = ['world-3d', 'canvas-2d', 'board-2d', 'node-graph', 'paint-2d', 'ink-canvas', 'tiled-map']

const clip = (value, size = 4000) => { const text = typeof value === 'string' ? value : JSON.stringify(value) ?? ''; return text.length > size ? `${text.slice(0, size)}…` : text }
const audience = item => item.semantics?.audience ?? (item.kind === 'interaction' ? 'input' : item.kind === 'view' && !item.inPalette ? 'chrome' : 'agent')
const write = (path, text) => { writeFileSync(`${path}.next`, text); renameSync(`${path}.next`, path) }

class CallFailure extends Error {
  constructor(tool, code, detail) { super(`${tool}: ${code} ${detail?.message ? `${clip(detail.message)} ` : ''}${clip(detail, 600)}`); this.code = code }
}

/** 📇️ Every agent-visible action and command of the editor apps of one artifact kind, with what decides whether it may be invoked. */
function agentActions(row) {
  // the actions a run can reach are those of the built component: the source descriptor may already declare newer ones
  const built = options.models ? JSON.parse(readFileSync(options.models, 'utf8')).models.find(model => model.pluginId === row.owningPlugin) : undefined
  const manifest = JSON.parse(readFileSync(built ? join(built.root, '🔣️.json') : join(repoRoot, row.descriptor), 'utf8')).manifest
  const apps = manifest.apps.filter(app => app.role === 'editor' && app.dialect.artifactKind === row.artifactKind)
  const actions = apps.flatMap(app => [[app.commands ?? [], 'cmd.'], [app.actions ?? [], '']].flatMap(([list, infix]) => list.filter(item => audience(item) === 'agent').map(item => ({
    app: app.id,
    id: item.id,
    kind: item.kind,
    capabilityId: `${row.owningPlugin}.${app.id}.${infix}${item.id}`,
    destructive: Boolean(item.semantics?.effects?.destructive || item.semantics?.effects?.external),
    safe: ['mutation', 'view', 'interaction'].includes(item.kind) && !item.semantics?.effects?.destructive && !item.semantics?.effects?.external && !historyActions.test(item.id),
  }))))
  return {apps, actions, examples: manifest.examples ?? []}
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

const inputFor = schema => synthesize({...schema, type: 'object', default: undefined})

const sharedInputs = {inference_events: 'InferenceJobHandle', inference_cancel: 'InferenceJobHandle', action_cancel: 'Handle', transaction_commit: 'Handle', transaction_rollback: 'Handle', history_undo: 'Handle', history_redo: 'Handle'}
const pascal = tool => tool.split('_').map(word => word[0].toUpperCase() + word.slice(1)).join('')

/** 🧾️ Validators of the published tool output schemas: an answer that does not fit its schema is an untyped answer. */
async function outputShapes() {
  const schema = JSON.parse(readFileSync(schemaPath, 'utf8'))
  const {validator, check} = await publishedSchema(schema)
  if (!validator) return undefined
  return (tool, answer) => {
    const name = `${pascal(tool)}Output`
    if (!schema.$defs[name]) return undefined
    const errors = check(name, answer)
    return errors === undefined ? undefined : clip(errors, 300)
  }
}

/** 🔌️ One server over one workspace folder; every call is bounded, a timed out or dead server is replaced and the artifact reopened, and three losses in a row stop the kind. */
function liveServer(folder, logPath, artifactId, shapes) {
  let semio, losses = 0, created = false
  const untyped = {}
  const raw = async (tool, args) => {
    let answer
    try { answer = await semio.client.callTool({name: tool, arguments: args}, undefined, {timeout: callMs}) }
    catch (error) {
      const code = /timed out/i.test(error.message) ? 'TIMEOUT' : /closed|not connected|EPIPE/i.test(error.message) ? 'SERVER_DIED' : 'PROTOCOL'
      if (code !== 'PROTOCOL') { losses++; await server.close() }
      throw new CallFailure(tool, code, error.message)
    }
    losses = 0
    if (answer.isError) {
      if (typeof answer.structuredContent?.code !== 'string') untyped[tool] = `error answer without a code: ${clip(answer.content, 200)}`
      throw new CallFailure(tool, answer.structuredContent?.code ?? 'UNTYPED', answer.structuredContent ?? answer.content)
    }
    // a deferred answer is declared by the served tool, not by the result schema: its job's result is judged when it ends
    const violation = !shapes || answer.structuredContent?.jobHandle && answer.structuredContent.status === 'RUNNING' ? undefined : shapes(tool, answer.structuredContent)
    if (violation) untyped[tool] = violation
    return answer.structuredContent ?? {}
  }
  // a call that needs longer than the server's wait answers with a job; only the job's end is the call's answer
  const settled = async (tool, answer) => {
    if (!answer?.jobHandle || !['QUEUED', 'RUNNING', 'PENDING'].includes(answer.status) || /^(job_|inference_)/.test(tool)) return answer
    const deadline = Date.now() + Math.max(callMs, 1200000)
    let job = answer
    while (['QUEUED', 'RUNNING', 'PENDING'].includes(job.status)) {
      if (Date.now() > deadline) throw new CallFailure(tool, 'TIMEOUT', `job still ${job.status}`)
      await new Promise(done => setTimeout(done, 1000))
      job = await raw('job_get', {jobHandle: answer.jobHandle})
    }
    if (job.status !== 'SUCCEEDED') throw new CallFailure(tool, job.error?.code ?? job.status, job.error ?? job)
    const result = job.result?.structuredContent ?? job.result ?? job
    const violation = job.result?.structuredContent && shapes(tool, result)
    if (violation) untyped[tool] = violation
    return result
  }
  const updated = []
  const timings = []
  const server = {
    untyped,
    timings,
    async lose(tool, args) {
      try { await semio.client.callTool({name: tool, arguments: args}, undefined, {timeout: 1}) }
      catch (error) { if (/timed out/i.test(error.message)) return; throw error }
      throw new CallFailure(tool, 'PROTOCOL', 'the call answered within one millisecond, so no timeout could be provoked')
    },
    async updates(uri, change) {
      await server.call('artifact_open', {artifactId})
      semio.client.setNotificationHandler(ResourceUpdatedNotificationSchema, note => { updated.push(note.params.uri) })
      await semio.client.subscribeResource({uri}, {timeout: callMs})
      updated.length = 0
      await change()
      const deadline = Date.now() + 10000
      while (!updated.includes(uri) && Date.now() < deadline) await new Promise(done => setTimeout(done, 100))
      const seen = updated.includes(uri)
      await semio.client.unsubscribeResource({uri}, {timeout: callMs})
      return seen
    },
    async close() { try { await semio?.close() } catch {} finally { semio = undefined } },
    async call(tool, args) {
      const started = performance.now()
      const timed = code => timings.push({tool, seconds: Math.round(performance.now() - started) / 1000, ...(code ? {code} : {})})
      if (losses >= 3) throw new CallFailure(tool, 'UNRESPONSIVE', 'three calls in a row were lost')
      if (!semio) {
        semio = await openSemio(folder, logPath, {gateway: options.gateway, catalog: options.catalog, startupMs: Math.max(callMs, 600000)})
        if (created && tool !== 'artifact_open') await raw('artifact_open', {artifactId}).catch(() => {})
      }
      if (!semio.tools.has(tool)) throw new CallFailure(tool, 'TOOL_MISSING', 'not published by the server')
      try {
        const answer = await settled(tool, await raw(tool, args))
        if (tool === 'artifact_create') created = true
        timed()
        return answer
      } catch (error) { timed(error.code ?? 'ERROR'); throw error }
    },
    resume() { created = true },
  }
  return server
}

/** 🧪️ A stand-in server that checks every call against the published tool input schemas and answers the smallest shape the run reads. */
async function dryServer(schemaPath) {
  const schema = JSON.parse(readFileSync(schemaPath, 'utf8'))
  const {validator, check} = await publishedSchema(schema)
  const violations = new Map()
  let revision = 0
  const viewOnly = ['setActiveExample', 'setSelectedCheckId', 'clearPreview']
  const available = Object.fromEntries(facetNames.map(name => [name, {available: true}]))
  const answers = {
    artifact_create: () => ({status: 'SUCCEEDED'}),
    artifact_open: () => ({kind: 'dry', sizeBytes: 1}),
    ui_focus: () => ({ok: true}), ui_reveal: () => ({}), ui_dialog_open: () => ({}), context_resolve: () => ({}), conversation_reply: () => ({}), job_cancel: () => ({}), conflict_resolve: () => ({}),
    action_cancel: () => ({}), transaction_begin: () => ({transactionHandle: 'tx_dry'}), transaction_commit: () => ({}), transaction_rollback: () => ({}), history_undo: () => ({}), history_redo: () => ({}),
    inference_submit: () => ({jobHandle: 'job_dry'}), inference_events: () => ({}), inference_approve: () => ({}), inference_cancel: () => ({}),
    artifact_export: () => ({contentBytes: 1, format: 'dry'}),
    artifact_validate: () => ({schema: 'dry'}),
    capabilities_search: () => ({results: [], nextCursor: null}),
    ui_command: () => ({ok: true, shell: 'headless'}),
    inference_run: () => ({status: 'SUCCEEDED'}),
    artifact_snapshot: () => ({contentStamp: {contentSha256: String(revision)}}),
    artifact_state: () => ({untrusted: {content: {facets: {...available, document: {available: true, value: {json: {revision}}}}}}, nextCursor: null}),
    history_get: () => ({revision: {artifactId: 'dry', headEditId: 'edit-1', cursor: String(revision)}, untrusted: {content: {entries: [{editId: 'edit-1', applied: false, entrySeq: 1}], checkpoints: [], alternatives: []}}, nextCursor: null, canUndo: true}),
    history_apply: ({verb}) => { revision += verb === 'undo' ? -1 : 1; return {changed: true, head: {}} },
    ui_state: () => ({shell: 'headless', revision: 1, untrusted: {content: {}}}),
    view_get: () => ({untrusted: {content: {selection: {status: 'available', value: {}}}}, verbs: {items: viewOnly.map(verbId => ({verbId, inputSchema: {type: 'object'}})), total: viewOnly.length, nextCursor: null}}),
    view_apply: () => ({invocation: {status: 'SUCCEEDED'}}),
    inference_list: () => ({declared: [{inferenceSchema: 's.dry.inference/v1'}], nextCursor: null}),
    inference_get: () => ({status: 'SUCCEEDED'}),
    job_get: () => ({status: 'SUCCEEDED'}),
    capabilities_describe: () => ({inputSchema: {type: 'object'}}),
    action_prepare: ({capabilityId, target}) => {
      if (viewOnly.includes(capabilityId.split('.').pop())) throw new CallFailure('action_prepare', 'ERROR', 'view-only: run it with view_apply')
      return {preparedHandle: 'prep_dry', expectedRevision: {artifactId: target.artifactRef, headEditId: 'edit-1', cursor: '0'}}
    },
    action_invoke: () => { revision++; return {status: 'SUCCEEDED', postconditions: ['edit:edit-1'], clipboard: {fragment: 1}} },
  }
  return {
    violations,
    validator,
    untyped: {},
    timings: [],
    updates: async (uri, change) => { await change(); return true },
    lose: async () => {},
    resume() {},
    close: async () => {},
    async call(tool, args) {
      const name = `${sharedInputs[tool] ?? pascal(tool)}Input`
      if (!schema.$defs[name]) violations.set(tool, `no schema ${name}`)
      else {
        const errors = validator && check(name, args)
        if (errors) violations.set(`${tool} ${errors}`, clip(args, 300))
      }
      return answers[tool](args)
    },
  }
}

/** 📄️ All pages of a cursor tool. */
async function pages(server, tool, args, take) {
  let cursor, last
  do {
    last = await server.call(tool, {...args, ...(cursor ? {cursor} : {})})
    cursor = take(last) ?? last.nextCursor
  } while (cursor)
  return last
}

async function state(server, artifactRef) {
  const facets = {}
  await pages(server, 'artifact_state', {artifactRef}, page => { Object.assign(facets, page.untrusted?.content?.facets) })
  return facets
}

async function history(server, artifactRef) {
  const entries = []
  const head = await pages(server, 'history_get', {artifactRef}, page => { for (const entry of page.untrusted?.content?.entries ?? []) if (!entries.some(value => value.editId === entry.editId)) entries.push(entry) })
  return {entries: entries.map(entry => [entry.editId, entry.applied]), canUndo: head.canUndo, activeAlternativeId: head.activeAlternativeId ?? null, currentCheckpointId: head.currentCheckpointId ?? null}
}

async function verbs(server, artifactRef) {
  const items = []
  let cursor, report
  do {
    report = await server.call('view_get', {artifactRef, locale: 'en', limit: 200, ...(cursor ? {cursor} : {})})
    items.push(...report.verbs?.items ?? [])
    cursor = report.verbs?.nextCursor
  } while (cursor)
  return {report, items}
}

async function inference(server, artifactId, inferenceSchema, tool) {
  let result = await server.call(tool, {artifactId, inferenceSchema})
  const deadline = Date.now() + callMs
  while (result.jobHandle && ['QUEUED', 'RUNNING', 'PENDING'].includes(result.status)) {
    if (Date.now() > deadline) throw new CallFailure('job_get', 'TIMEOUT', result.status)
    await new Promise(done => setTimeout(done, 500))
    result = await server.call('job_get', {jobHandle: result.jobHandle})
  }
  if (['FAILED', 'CANCELLED'].includes(result.status)) throw new CallFailure(tool, result.status, result)
  return result.status ?? 'answered'
}

const stamp = async (server, artifactId) => (await server.call('artifact_snapshot', {artifactId})).contentStamp?.contentSha256
/** 🧾️ The document itself, compared independently of the content stamp. */
const content = async (server, artifactId) => {
  const held = (await state(server, artifactId)).document?.value
  const value = held?.json ?? held?.dsl
  if (value === undefined) throw new Error('the document facet has no content to compare')
  return value
}
const persistent = facets => Object.fromEntries(Object.entries(facets).filter(([name]) => !['presence', 'interaction'].includes(name)))

const namesElement = ([name, value]) => /(^(id|ids|target|targets)|Id|Ids)$/.test(name) && ['string', 'array'].includes(value.type)

/** 🪪️ The required arguments of a schema, with every argument that names an element bound to one the document holds: a refusal of an id that does not exist proves nothing about the action. */
async function existingInput(server, artifactId, schema) {
  const input = inputFor(schema)
  const refers = Object.entries(schema?.properties ?? {}).filter(namesElement)
  if (!refers.length) return input
  const document = (await state(server, artifactId)).document?.value?.json
  for (const [name, value] of refers) {
    const held = document?.[`${name.replace(/(Id|Ids|^id|^ids)$/, '')}s`]
    const id = (Array.isArray(held) ? held.find(item => typeof item?.id === 'string')?.id : undefined) ?? documentIds(document).at(-1)
    if (id !== undefined) input[name] = value.type === 'array' ? [id] : id
  }
  return input
}

/** 🎬️ One capability through prepare and, when safe, invoke; an action that only changes the view runs as its view verb. */
async function drive(server, row, record, action) {
  const outcome = {id: action.id, kind: action.kind, safe: action.safe}
  const classify = error => noHandler.test(error.message) ? 'no-handler' : error.code ?? 'ERROR'
  let input = {}
  try {
    input = await existingInput(server, record.artifactId, (await server.call('capabilities_describe', {capabilityId: action.capabilityId})).inputSchema)
  } catch (error) { return {...outcome, prepare: 'unpublished', detail: clip(error.message)} }
  const target = {artifactRef: record.artifactId, pluginId: row.owningPlugin, appId: action.app}
  let prepared
  try {
    prepared = await server.call('action_prepare', {capabilityId: action.capabilityId, target, input})
    outcome.prepare = 'ok'
  } catch (error) {
    const verb = /view-only|view_apply/i.test(error.message) ? (await verbs(server, record.artifactId)).items.find(item => item.verbId === action.id || item.verbId.endsWith(`.${action.id}`)) : undefined
    if (!verb) return {...outcome, prepare: classify(error), detail: clip(error.message)}
    outcome.prepare = 'view'
    if (!action.safe) return outcome
    try {
      const result = await server.call('view_apply', {artifactRef: record.artifactId, locale: 'en', verbId: verb.verbId, input: inputFor(verb.inputSchema)})
      return {...outcome, invoke: result.invocation?.status === 'SUCCEEDED' ? 'ok' : clip(result.invocation, 120)}
    } catch (failure) { return {...outcome, invoke: classify(failure), detail: clip(failure.message)} }
  }
  if (!action.safe) return outcome
  try {
    const invoked = await server.call('action_invoke', {preparedActionHandle: prepared.preparedHandle, ...(prepared.expectedRevision ? {expectedRevision: prepared.expectedRevision} : {})})
    return {...outcome, invoke: invoked.status === 'SUCCEEDED' ? 'ok' : invoked.status}
  } catch (error) { return {...outcome, invoke: classify(error), detail: clip(error.message)} }
}

function documentIds(document) {
  const ids = []
  const walk = value => {
    if (Array.isArray(value)) value.forEach(walk)
    else if (value && typeof value === 'object') for (const [key, item] of Object.entries(value)) { if (/^id$|Id$/.test(key) && typeof item === 'string') ids.push(item); walk(item) }
  }
  walk(document)
  return [...new Set(ids)]
}

/** 🧰️ Argument sets to try for one action, from the smallest the schema accepts to ids taken from the open document. */
function* argumentSets(schema, document) {
  const minimal = inputFor(schema)
  yield minimal
  const properties = Object.entries(schema?.properties ?? {})
  if (!properties.length) return
  const full = Object.fromEntries(properties.map(([key, value]) => [key, synthesize(value)]))
  yield full
  const refers = ([key, value]) => (/(^id|Id|Ids|ids)$/.test(key)) && ['string', 'array'].includes(value.type)
  for (const id of documentIds(document).slice(0, 2)) {
    if (!properties.some(refers)) break
    const bind = base => ({...base, ...Object.fromEntries(properties.filter(refers).map(([key, value]) => [key, value.type === 'array' ? [id] : id]))})
    yield bind(minimal)
    yield bind(full)
  }
  const second = Object.fromEntries(properties.filter(([, value]) => value.enum?.length > 1).map(([key, value]) => [key, value.enum[1]]))
  if (Object.keys(second).length) yield {...full, ...second}
}

/** ✏️ The first safe action that really changes the document, additive verbs first. */
async function mutate(server, row, record, actions) {
  const id = record.artifactId
  const document = (await state(server, id)).document?.value?.json
  const rank = action => /^(add|create|insert|new|paint|draw)/i.test(action.id) ? 0 : /^(set|rename|update|patch|move|translate|change)/i.test(action.id) ? 1 : 2
  const candidates = actions.filter(action => action.safe && action.kind === 'mutation').sort((left, right) => rank(left) - rank(right))
  if (!candidates.length) skip('the kind declares no safe mutation action')
  const tried = []
  const failures = []
  const note = text => { tried.push(text); failures.push(needsHuman(text)) }
  let calls = 0
  for (const action of candidates) {
    if (calls >= Number(options.attempts)) break
    let schema
    try { schema = (await server.call('capabilities_describe', {capabilityId: action.capabilityId})).inputSchema }
    catch (error) { note(`${action.id}: ${clip(error.message, 120)}`); calls++; continue }
    for (const input of argumentSets(schema, document)) {
      if (calls++ >= Number(options.attempts)) break
      try {
        const before = await content(server, id)
        const prepared = await server.call('action_prepare', {capabilityId: action.capabilityId, target: {artifactRef: id, pluginId: row.owningPlugin, appId: action.app}, input})
        const invoked = await server.call('action_invoke', {preparedActionHandle: prepared.preparedHandle, ...(prepared.expectedRevision ? {expectedRevision: prepared.expectedRevision} : {})})
        if (invoked.status !== 'SUCCEEDED') { note(`${action.id}: ${invoked.status}`); if (needsHuman(invoked.status)) break; continue }
        if (isDeepStrictEqual(await content(server, id), before)) { note(`${action.id}: succeeded without a content change`); break }
        record.mutation = {capabilityId: action.capabilityId, input}
        return `${action.id} ${clip(input, 120)} after ${calls} attempt(s)`
      } catch (error) {
        note(`${action.id}: ${clip(error.message, 160)}`)
        if (error.code === 'APPROVAL_REQUIRED' || ['TIMEOUT', 'SERVER_DIED', 'UNRESPONSIVE', 'TOOL_MISSING', 'BUDGET_EXCEEDED'].includes(error.code) || noHandler.test(error.message)) break
      }
    }
  }
  if (failures.length && failures.every(Boolean)) throw humanNeeded(`every tried action waits for a human in ${calls} attempt(s): ${tried.join(' ; ')}`)
  throw new Error(`no action changed the document in ${calls} attempt(s): ${tried.join(' ; ')}`)
}

/** 🛠️ One framework verb through prepare and invoke, with the arguments its published schema requires plus `given`. */
async function framework(server, record, row, verb, given = {}) {
  const capabilityId = `framework.${verb}`
  const schema = (await server.call('capabilities_describe', {capabilityId})).inputSchema
  const input = {...await existingInput(server, record.artifactId, schema), ...Object.fromEntries(Object.entries(given).filter(([name]) => !schema?.properties || name in schema.properties))}
  const prepared = await server.call('action_prepare', {capabilityId, target: {artifactRef: record.artifactId, pluginId: row.owningPlugin}, input})
  const invoked = await server.call('action_invoke', {preparedActionHandle: prepared.preparedHandle, ...(prepared.expectedRevision ? {expectedRevision: prepared.expectedRevision} : {})})
  if (invoked.status !== 'SUCCEEDED') throw new Error(`${verb} ended ${invoked.status}`)
  return {prepared, invoked}
}

/** 🔦️ The first value under one of `names` anywhere in an answer. */
function findValue(value, names) {
  if (!value || typeof value !== 'object') return undefined
  for (const name of names) if (value[name] !== undefined) return value[name]
  for (const item of Object.values(value)) { const found = findValue(item, names); if (found !== undefined) return found }
}

/** 📨️ A call whose typed refusal of an unusable argument is as good an answer as success; a lost, missing, untyped or failing answer is not. */
async function answered(server, tool, args) {
  try { await server.call(tool, args); return `${tool} ok` }
  catch (error) {
    if (broken.includes(error.code) || error.code === 'APPROVAL_REQUIRED') throw error
    return `${tool} refused ${error.code}`
  }
}

const skip = message => { throw Object.assign(new Error(message), {notApplicable: true}) }

/** ⏩️ A history verb that must report a change. */
async function apply(server, artifactRef, verb, args = {}) {
  const {revision} = await server.call('history_get', {artifactRef, limit: 1})
  const result = await server.call('history_apply', {artifactRef, verb, expectedRevision: revision, idempotencyKey: `${artifactRef}-${verb}-${Date.now()}`, ...args})
  if (result.changed !== true) throw new Error(`${verb} changed nothing: ${clip(result.reason ?? result)}`)
  return result
}

async function historyContent(server, artifactRef) {
  const all = {entries: [], checkpoints: [], alternatives: []}
  const head = await pages(server, 'history_get', {artifactRef}, page => { for (const key of Object.keys(all)) all[key].push(...page.untrusted?.content?.[key] ?? []) })
  return {...head, ...all}
}

const idOf = (item, key) => item?.[key] ?? item?.id

async function journey(server, row, record, save) {
  const {apps, actions, examples} = agentActions(row)
  const id = record.artifactId
  const check = async (name, body) => {
    if (only && !only.has(name)) return false
    if (record.checks[name]) return record.checks[name].status === 'pass'
    const first = server.timings.length, started = performance.now()
    try { record.checks[name] = {status: 'pass', detail: clip(await body() ?? '', 300)} }
    catch (error) { record.checks[name] = {status: error.notRun ? 'not-run' : error.notApplicable ? 'n/a' : error.approval || error.code === 'APPROVAL_REQUIRED' ? 'approval' : error.budget || overBudget(error.message) ? 'budget' : 'fail', detail: clip(error.message, 2000)} }
    Object.assign(record.checks[name], {seconds: Math.round(performance.now() - started) / 1000, calls: server.timings.slice(first)})
    save()
    console.log(`  ${name}: ${record.checks[name].status}${record.checks[name].status === 'pass' ? '' : ` ${clip(record.checks[name].detail, 200)}`}`)
    return record.checks[name].status === 'pass'
  }

  await check('ui-state', async () => `shell ${(await server.call('ui_state', {includeCommands: true})).shell}`)
  await check('ui-command', async () => {
    const {commands = [], $defs = {}} = (await server.call('ui_state', {includeCommands: true})).catalog ?? {}
    const expand = schema => schema?.$ref ? expand($defs[schema.$ref.split('/').pop()]) : Array.isArray(schema) ? schema.map(expand) : schema && typeof schema === 'object' ? Object.fromEntries(Object.entries(schema).map(([key, value]) => [key, expand(value)])) : schema
    const count = item => Object.keys(item.arguments?.properties ?? {}).length
    const candidates = commands.filter(item => !item.destructive).sort((left, right) => count(left) - count(right)).slice(0, 8)
    if (!candidates.length) skip('ui_state publishes no non-destructive shell command')
    const failed = []
    for (const command of candidates) {
      const name = command.capabilityId ?? command.id
      try {
        const result = await server.call('ui_command', {command: name, arguments: inputFor(expand(command.arguments))})
        if (result.ok) return `${name} on ${result.shell}${failed.length ? `; refused before: ${failed.join(' ; ')}` : ''}`
        failed.push(`${name}: not ok`)
      } catch (error) { failed.push(`${name}: ${clip(error.message, 200)}`) }
    }
    throw new Error(failed.join(' ; '))
  })

  const answers = async calls => { const results = []; for (const [tool, args] of calls) results.push(await answered(server, tool, args)); return results.join(', ') }
  await check('ui-surface', () => answers([['ui_focus', {}], ['ui_reveal', {anchor: 'top-left', path: ['harness']}], ['ui_dialog_open', {dialogId: 'harness.dialog'}]]))
  await check('context', async () => { await server.call('context_resolve', {locale: 'en'}); return 'resolved' })
  await check('conversation', () => answers([['conversation_reply', {text: 'harness'}]]))
  await check('job', () => answers([['job_get', {jobHandle: 'job_harness_unknown'}], ['job_cancel', {jobHandle: 'job_harness_unknown'}]]))

  await check('capabilities', async () => {
    const listed = new Set()
    // framework verbs are published once, as framework.<id>, and a search for one owner drops the others
    for (const owner of [row.owningPlugin, 'framework']) await pages(server, 'capabilities_search', {query: '', owner, limit: 100}, page => { for (const hit of page.results ?? []) listed.add(hit.capabilityId) })
    const byPlugin = actions.filter(action => listed.has(action.capabilityId))
    const byFramework = actions.filter(action => !listed.has(action.capabilityId) && listed.has(`framework.${action.id}`))
    const missing = actions.filter(action => !listed.has(action.capabilityId) && !listed.has(`framework.${action.id}`)).map(action => action.id)
    const counts = `${actions.length} declared: ${byPlugin.length} published by the plugin, ${byFramework.length} by the framework, ${missing.length} missing`
    if (missing.length) throw new Error(`${counts}: ${missing.join(' ')}`)
    return counts
  })

  // an editor without setActiveExample gets the repository's example of its kind as the document it is created with
  const sample = actions.some(action => action.id === 'setActiveExample') ? undefined : examples.find(example => example.artifactJson?.split('\n')[0].includes(`.${row.artifactKind.split('.').pop()}.dsl`))
  const created = await check('create', async () => {
    const declared = apps.flatMap(app => app.artifactKinds ?? []).filter(kind => kind.id === row.artifactKind)
    const errors = []
    for (const kind of new Set([apps[0]?.id, row.artifactKind, ...declared.flatMap(kind => [kind.schema, kind.sourceFormat])].filter(Boolean))) {
      if (sample) {
        try { await server.call('artifact_create', {artifactId: id, kind, initial: sample.artifactJson}); record.kindUsed = kind; record.sample = sample.id; return `${kind} with example ${sample.id}` }
        catch (error) { record.sampleRefused = `${sample.id}: ${clip(error.message, 200)}` }
      }
      try { await server.call('artifact_create', {artifactId: id, kind}); record.kindUsed = kind; return kind }
      catch (error) {
        errors.push(`${kind}: ${clip(error.message, 250)}`)
        if (error.code !== 'INPUT_INVALID') break
      }
    }
    throw new Error(errors.join(' ; '))
  })
  if (created) server.resume()
  if (!created || !await check('open', async () => (await server.call('artifact_open', {artifactId: id})).kind)) {
    for (const name of checkNames) record.checks[name] ??= {status: 'fail', detail: 'blocked: the document could not be created and opened'}
    record.done = true
    return
  }

  // without an example the kind's own actions build a small document: those named in seeds.json, else one more entry in the first list of the document's own JSON
  const build = async () => {
    const run = async (name, input) => {
      const action = actions.find(candidate => candidate.id === name)
      if (!action) return `${name}: not declared`
      const {preparedHandle} = await server.call('action_prepare', {capabilityId: action.capabilityId, target: {artifactRef: id, pluginId: row.owningPlugin, appId: action.app}, input})
      const {status} = await server.call('action_invoke', {preparedActionHandle: preparedHandle})
      return status === 'SUCCEEDED' ? undefined : `${name}: ${status}`
    }
    let steps = seeds[row.artifactKind]
    if (!steps) {
      const found = firstList((await state(server, id)).document?.value?.json)
      if (!found || !actions.some(action => action.id === 'insertSnapshotValue')) skip('no example, no constructive action of seeds.json and no list in the document to extend')
      steps = [['insertSnapshotValue', {path: `${found.path}/-`, value: found.items[0] ?? 'harness'}]]
    }
    const before = await stamp(server, id)
    const failed = []
    for (const [name, input] of steps) {
      const problem = await run(name, input).catch(error => `${name}: ${clip(error.message, 200)}`)
      if (problem) failed.push(problem)
    }
    if (failed.length) throw new Error(failed.join(' ; '))
    if (await stamp(server, id) === before) throw new Error(`${steps.map(([name]) => name).join(', ')} succeeded and left the document as it was`)
    return `built by ${steps.map(([name]) => name).join(', ')}`
  }
  // the sample content of the run is the repository's own: the plugin's examples, loaded by the editor's own action
  await check('seed', async () => {
    const loader = actions.find(action => action.id === 'setActiveExample')
    if (record.sample) return `example ${record.sample} at create`
    if (record.sampleRefused) throw new Error(`the example was refused at create: ${record.sampleRefused}`)
    if (!loader || !examples.length) return build()
    const {inputSchema} = await server.call('capabilities_describe', {capabilityId: loader.capabilityId})
    const failed = []
    for (const example of examples.slice(0, 4)) {
      const input = inputFor(inputSchema) ?? {}
      for (const key of Object.keys(inputSchema?.properties ?? {})) if (/example|^id$/i.test(key)) input[key] = example.id
      try {
        const result = await server.call('view_apply', {artifactRef: id, locale: 'en', verbId: loader.id, input})
        if (!result.invocation || result.invocation.status === 'SUCCEEDED') return `example ${example.id}`
        failed.push(`${example.id}: ${result.invocation.status}`)
      } catch (error) { failed.push(`${example.id}: ${clip(error.message, 200)}`) }
    }
    throw new Error(failed.join(' ; '))
  })
  await check('snapshot', () => stamp(server, id))
  const acknowledged = async () => {
    const {canUndo, ...revision} = await history(server, id)
    return {stamp: await stamp(server, id), history: revision}
  }
  const durable = async () => {
    const expected = await acknowledged()
    const differs = async when => {
      const found = await acknowledged()
      const lost = Object.keys(expected).filter(key => !isDeepStrictEqual(expected[key], found[key]))
      if (lost.length) throw new Error(`${when}, not the last acknowledged revision: ${lost.map(key => `${key} ${clip(expected[key], 200)} → ${clip(found[key], 200)}`).join(' ; ')}`)
    }
    await server.lose('artifact_state', {artifactRef: id})
    await differs('after a timed-out call')
    await server.close()
    await server.call('artifact_open', {artifactId: id})
    await differs('after a restart of the gateway')
    await server.lose('artifact_state', {artifactRef: id})
    await server.close()
    await server.call('artifact_open', {artifactId: id})
    await differs('after a restart during a call')
    return `${expected.history.entries.length} edits, content ${String(expected.stamp).slice(0, 12)}`
  }
  let facets
  const facet = async name => {
    facets ??= await state(server, id)
    const value = facets[name]
    if (!value) throw new Error(`artifact_state answered no ${name} facet`)
    if (!value.available) {
      if (/probe-without-facet|folder-without/.test(JSON.stringify(value.reason))) skip(clip(value.reason, 200))
      throw new Error(`unavailable: ${clip(value.reason)}`)
    }
    return value.value
  }
  await check('document-json', async () => { const value = await facet('document'); if (value.json === undefined) throw new Error(`no json: ${clip(value.jsonReason ?? value)}`); return clip(value.json, 80) })
  await check('document-dsl', async () => {
    const value = await facet('document')
    if (value.dsl !== undefined) return `${value.dsl.length} characters`
    if (value.dslReason?.code === 'kind-without-dsl') skip('the kind has no text form')
    throw new Error(`no dsl: ${clip(value.dslReason ?? value)}`)
  })
  await check('schema', async () => { const value = await facet('document'); if (!value.schema) throw new Error('the document facet names no schema'); return value.schema })
  for (const name of ['config', 'windowConfigs', 'children', 'conflicts']) await check(name, async () => clip(await facet(name), 120))

  let view
  const viewReport = async () => view ??= await verbs(server, id)
  const viewFacet = async name => {
    const value = (await viewReport()).report.untrusted?.content?.[name]
    if (value?.status !== 'available') throw new Error(`${name}: ${clip(value)}`)
    return value.value
  }
  const applyView = async body => {
    const result = await server.call('view_apply', {artifactRef: id, locale: 'en', ...body})
    if (result.invocation && result.invocation.status !== 'SUCCEEDED') throw new Error(clip(result.invocation))
    return result
  }
  await check('draft', async () => clip(await viewFacet('draft'), 120))
  await check('every-window', async () => {
    const declared = [...new Set(apps.flatMap(app => (app.windowKinds ?? []).map(kind => kind.id)))]
    if (!declared.length) skip('the editor declares no window kind')
    const shown = JSON.stringify((await viewReport()).report)
    const missing = declared.filter(kind => !shown.includes(`"${kind}"`))
    if (missing.length) throw new Error(`view_get names none of the window kinds ${missing.join(' ')}`)
    return declared.join(' ')
  })
  await check('windows', async () => {
    const {report} = await viewReport()
    const window = report.activeWindow?.windowId ?? report.activeWindow?.id
    if (!window) throw new Error(`view_get names no active window: ${clip(report.activeWindow ?? report.roster)}`)
    await applyView({window})
    return window
  })
  await check('action', () => mutate(server, row, record, actions))
  const acted = record.checks.action.status === 'pass'
  await check('durability', async () => {
    if (!acted) throw new Error('blocked: no edit was acknowledged, so nothing can be shown to survive')
    return durable()
  })
  const needsEdit = () => {
    if (record.checks.action.status === 'n/a') skip('the kind declares no safe mutation action')
    if (!acted) throw Object.assign(new Error('blocked: no action changed the document'), {budget: record.checks.action.status === 'budget', approval: record.checks.action.status === 'approval'})
  }
  const viewState = async () => (await server.call('view_get', {artifactRef: id, locale: 'en', facets: ['selection', 'config', 'windowConfigs', 'draft']})).untrusted?.content
  await check('selection', async () => {
    view = undefined
    const domain = apps.flatMap(app => app.interactions ?? [])[0]
    if (!domain) skip('the editor declares no interaction domain')
    const verbs = (await viewReport()).items
    const named = name => {
      const verb = verbs.find(item => item.verbId === name || item.verbId.endsWith(`.${name}`))
      if (!verb) throw new Error(`view_get publishes no ${name} verb`)
      return verb.verbId
    }
    const held = async () => (await viewState())?.selection
    await applyView({verbId: named('selectAll'), input: {}})
    let seen = await held()
    const listed = seen?.value?.state?.selection?.[domain.id]
    if (!listed?.ids?.length) throw new Error(`selectAll lists no target of ${domain.id}: ${clip(seen)}`)
    const target = listed.ids.at(-1)
    await applyView({verbId: named('interactionSelect'), input: {domainId: domain.id, targets: JSON.stringify([{granularity: listed.granularity, id: target}]), merge: 'replace'}})
    seen = await held()
    const kept = seen?.value?.state?.selection?.[domain.id]?.ids
    if (JSON.stringify(kept) !== JSON.stringify([target])) throw new Error(`the listed target ${target} is not the selection afterwards: ${clip(seen)}`)
    return `${domain.id} ${listed.granularity} ${target}`
  })
  await check('camera', async () => {
    const surfaces = apps.flatMap(app => app.windowKinds ?? []).map(window => window.surfaceKind)
    const {items} = await viewReport()
    const verb = items.find(item => item.verbId === 'setCamera' || item.verbId.endsWith('.setCamera')) ?? items.find(item => /camera|zoom|fitview|orbit/i.test(item.verbId))
    if (!verb) {
      if (surfaces.some(surface => spatial.includes(surface))) throw new Error(`no camera verb for the spatial surfaces ${[...new Set(surfaces)].join(' ')}`)
      skip(`no spatial surface: ${[...new Set(surfaces)].join(' ')}`)
    }
    const before = await viewState()
    await applyView({verbId: verb.verbId, input: inputFor(verb.inputSchema)})
    if (isDeepStrictEqual(before, await viewState())) throw new Error(`${verb.verbId} succeeded but no view state changed`)
    return verb.verbId
  })
  const prepare = async () => {
    const {capabilityId, input} = record.mutation
    const action = actions.find(item => item.capabilityId === capabilityId)
    return server.call('action_prepare', {capabilityId, target: {artifactRef: id, pluginId: row.owningPlugin, appId: action.app}, input})
  }
  await check('action-cancel', async () => { needsEdit(); await server.call('action_cancel', {preparedActionHandle: (await prepare()).preparedHandle}) })
  await check('transaction', async () => {
    needsEdit()
    for (const end of ['transaction_rollback', 'transaction_commit']) {
      const {transactionHandle} = await server.call('transaction_begin', {preparedHandles: [(await prepare()).preparedHandle]})
      await server.call(end, {transactionHandle})
    }
    return 'rolled back and committed'
  })
  await check('undo-token', async () => {
    needsEdit()
    const invoked = await server.call('action_invoke', {preparedActionHandle: (await prepare()).preparedHandle})
    if (!invoked.undoToken) throw new Error(`action_invoke answered no undo token (${clip(invoked, 200)})`)
    await server.call('history_undo', {undoToken: invoked.undoToken})
    await server.call('history_redo', {undoToken: invoked.undoToken})
  })
  await check('subscription', async () => {
    needsEdit()
    if (!await server.updates(`semio://artifact/${id}`, async () => { await server.call('action_invoke', {preparedActionHandle: (await prepare()).preparedHandle}) })) throw new Error('no resources/updated notification followed the action')
    return 'resources/updated received'
  })
  await check('history-get', async () => {
    const content = await historyContent(server, id)
    if (acted && !content.entries.length) throw new Error('the action left no history entry')
    return `${content.entries.length} entries, ${content.checkpoints.length} checkpoints, ${content.alternatives.length} alternatives`
  })
  let beforeUndo
  await check('undo', async () => {
    needsEdit()
    beforeUndo = await content(server, id)
    await apply(server, id, 'undo')
    if (isDeepStrictEqual(await content(server, id), beforeUndo)) throw new Error('the document did not change')
  })
  await check('redo', async () => {
    needsEdit()
    if (record.checks.undo.status !== 'pass' || !beforeUndo) throw new Error('blocked: nothing was undone in this run')
    await apply(server, id, 'redo')
    const now = await content(server, id)
    if (!isDeepStrictEqual(now, beforeUndo)) throw new Error(`the document differs from before the undo: ${clip(beforeUndo, 200)} → ${clip(now, 200)}`)
  })
  let checkpointId
  await check('checkpoint', async () => {
    needsEdit()
    await apply(server, id, 'commitCheckpoint', {message: 'harness checkpoint'})
    checkpointId = idOf((await historyContent(server, id)).checkpoints.at(-1), 'checkpointId')
    if (!checkpointId) throw new Error('history_get lists no checkpoint')
    return checkpointId
  })
  await check('alternative', async () => {
    needsEdit()
    const first = (await historyContent(server, id)).activeAlternativeId
    await apply(server, id, 'createAlternative', {name: 'harness alternative'})
    const content = await historyContent(server, id)
    const other = first ?? idOf(content.alternatives.find(item => idOf(item, 'alternativeId') !== content.activeAlternativeId), 'alternativeId')
    if (!other) throw new Error(`no second alternative to switch to: ${clip(content.alternatives)}`)
    await apply(server, id, 'switchAlternative', {alternativeId: other})
    return `switched back to ${other}`
  })
  await check('checkout', async () => {
    needsEdit()
    checkpointId ??= idOf((await historyContent(server, id)).checkpoints.at(-1), 'checkpointId')
    if (!checkpointId) throw new Error('there is no checkpoint to check out')
    await apply(server, id, 'checkoutCheckpoint', {checkpointId})
  })
  await check('history-filter', async () => {
    for (const value of ['onlyMutations', 'all']) {
      const result = await server.call('history_apply', {artifactRef: id, verb: 'setHistoryCommandFilter', value})
      if (result.head?.commandFilter !== value) throw new Error(`filter ${value} answered ${clip(result.reason ?? result.head)}`)
    }
  })
  await check('revert', async () => {
    needsEdit()
    const entries = (await historyContent(server, id)).entries.filter(item => item.entrySeq !== undefined)
    if (!entries.length) throw new Error('no history entry carries an entrySeq')
    let refusal
    for (const {entrySeq} of entries.slice(0, 3)) {
      try { await apply(server, id, 'revertToCommand', {entrySeq}); return `reverted to ${entrySeq}` }
      catch (error) {
        if (!error.message.includes('changed nothing')) throw error
        refusal = error
      }
    }
    throw refusal
  })
  await check('restore', async () => {
    needsEdit()
    const undone = async () => (await historyContent(server, id)).entries.find(item => item.editId && item.applied === false)
    let first = await undone()
    if (!first) {
      await apply(server, id, 'undo')
      first = await undone()
    }
    if (!first) throw new Error('the history lists no undone edit, even after an undo')
    await apply(server, id, 'restore', {editId: first.editId})
    return `restored ${first.editId}`
  })

  await check('conflict-resolve', () => answered(server, 'conflict_resolve', {artifactRef: id}))
  await check('inferences', async () => {
    const declared = []
    await pages(server, 'inference_list', {artifactId: id, limit: 100}, page => { declared.push(...page.declared ?? []) })
    if (!declared.length) skip('the kind declares no inference')
    const failed = []
    for (const {inferenceSchema} of declared) for (const tool of ['inference_run', 'inference_get']) {
      try { await inference(server, id, inferenceSchema, tool) }
      catch (error) { failed.push(`${tool} ${inferenceSchema}: ${clip(error.message, 200)}`) }
    }
    if (failed.length) throw new Error(`${declared.length} declared: ${failed.join(' ; ')}`)
    return `${declared.length} run and read`
  })
  await check('inference-job', async () => {
    const [first] = (await server.call('inference_list', {artifactId: id, limit: 1})).declared ?? []
    if (!first) skip('the kind declares no inference')
    const {jobHandle} = await server.call('inference_submit', {documentId: id, inferenceSchema: first.inferenceSchema})
    if (!jobHandle) throw new Error('inference_submit answered no job handle')
    await server.call('inference_events', {jobHandle})
    const approval = await answered(server, 'inference_approve', {jobHandle, proposalHash: '0'.repeat(64)})
    try { await server.call('inference_cancel', {jobHandle}) }
    catch (error) {
      const {status} = await server.call('job_get', {jobHandle})
      if (!['SUCCEEDED', 'FAILED', 'CANCELLED'].includes(status)) throw new Error(`a ${status} job was not cancelled: ${clip(error.message)}`)
      return `${approval}, job already ${status}`
    }
    return `${approval}, cancelled`
  })
  await check('export', async () => {
    const first = await server.call('artifact_export', {artifactId: id})
    if (!first.contentBytes) throw new Error('the export is empty')
    const failed = []
    for (const format of (first.availablePorts ?? []).filter(port => port !== first.format)) {
      try { await server.call('artifact_export', {artifactId: id, format}) } catch (error) { failed.push(`${format}: ${clip(error.message, 200)}`) }
    }
    if (failed.length) throw new Error(failed.join(' ; '))
    return `${first.format}, ${first.contentBytes} bytes, and ${(first.availablePorts ?? []).length} port(s); declared ${clip(first.declaredExportFormats ?? [])}`
  })
  await check('import', async () => {
    const source = (await state(server, id)).document?.value?.json
    if (source === undefined) throw new Error('blocked: the document facet has no json to import')
    const copy = `${id}-import`.slice(0, 128)
    await server.call('artifact_create', {artifactId: copy, kind: record.kindUsed, initial: source})
    const imported = (await state(server, copy)).document?.value?.json
    if (!isDeepStrictEqual(imported, source)) throw new Error(`the imported document differs: ${clip(source, 150)} → ${clip(imported, 150)}`)
    return `imported as ${copy}`
  })
  await check('validate', async () => (await server.call('artifact_validate', {artifactId: id})).schema)
  await check('reopen', async () => {
    const facts = async () => ({stamp: await stamp(server, id), state: persistent(await state(server, id)), history: await history(server, id)})
    const earlier = await facts()
    await server.close()
    await server.call('artifact_open', {artifactId: id})
    const later = await facts()
    const lost = Object.keys(earlier).filter(key => !isDeepStrictEqual(earlier[key], later[key]))
    if (lost.length) throw new Error(`differs after reopen: ${lost.map(key => `${key} ${clip(earlier[key], 150)} → ${clip(later[key], 150)}`).join(' ; ')}`)
  })
  await check('unknown-id', async () => {
    for (const action of actions.filter(action => action.safe && action.kind === 'mutation')) {
      let schema
      try { schema = (await server.call('capabilities_describe', {capabilityId: action.capabilityId})).inputSchema }
      catch { continue }
      const refers = Object.entries(schema?.properties ?? {}).filter(namesElement)
      if (!refers.length) continue
      const input = {...inputFor(schema), ...Object.fromEntries(refers.map(([name, value]) => [name, value.type === 'array' ? ['harness-unknown-id'] : 'harness-unknown-id']))}
      try { await server.call('action_prepare', {capabilityId: action.capabilityId, target: {artifactRef: id, pluginId: row.owningPlugin, appId: action.app}, input}) }
      catch (error) {
        if (error.code === 'NOT_FOUND') return `${action.id} answered NOT_FOUND`
        throw new Error(`${action.id} on an id the document does not hold answered ${error.code ?? 'ERROR'}, not NOT_FOUND: ${clip(error.message, 200)}`)
      }
      throw new Error(`${action.id} accepted an id the document does not hold`)
    }
    skip('no safe mutation action names an element')
  })
  await check('clipboard', async () => {
    if (!['copy', 'cut', 'paste'].some(verb => actions.some(action => action.id === verb))) skip('the kind declares no clipboard action')
    const {verbs: offered} = await server.call('view_get', {artifactRef: id, locale: 'en'})
    const all = offered.items.find(item => item.verbId === 'selectAll' || item.verbId.endsWith('.selectAll'))
    const selectAll = async () => { if (all) await server.call('view_apply', {artifactRef: id, locale: 'en', verbId: all.verbId, input: inputFor(all.inputSchema)}) }
    const changes = async (verb, given) => {
      const before = await content(server, id)
      const answer = await framework(server, record, row, verb, given)
      if (verb !== 'copy' && isDeepStrictEqual(await content(server, id), before)) throw new Error(`${verb} succeeded without a content change`)
      return answer
    }
    const fragmentOf = (verb, answer) => {
      const fragment = findValue(answer, ['fragment', 'clipboard'])
      if (fragment === undefined) throw new Error(`${verb} handed out no clipboard fragment: ${clip(answer.invoked, 200)}`)
      return fragment
    }
    await selectAll()
    await changes('paste', {fragment: fragmentOf('copy', await changes('copy'))})
    await selectAll()
    await changes('paste', {fragment: fragmentOf('cut', await changes('cut'))})
    return 'copy, paste, cut and paste'
  })
  await check('history-edit', async () => {
    const first = roster.artifactKinds.find(other => other.owningPlugin === row.owningPlugin).artifactKind
    if (first !== row.artifactKind) skip(`tested once per plugin, on ${first}`)
    needsEdit()
    const begin = async () => {
      const entry = (await historyContent(server, id)).entries.find(item => item.editId && item.applied !== false)
      if (!entry) throw new Error('the history lists no applied edit to edit')
      await framework(server, record, row, 'historyEditBegin', {editId: entry.editId, entrySeq: entry.entrySeq})
    }
    const before = await content(server, id)
    await begin()
    await framework(server, record, row, 'historyEditDiscard')
    await framework(server, record, row, 'historyEditExit')
    if (!isDeepStrictEqual(await content(server, id), before)) throw new Error('a discarded edit changed the document')
    await begin()
    for (const verb of ['historyEditWithdraw', 'historyEditAccept', 'historyEditFinalize', 'historyEditCommit']) await framework(server, record, row, verb)
    if (isDeepStrictEqual(await content(server, id), before)) throw new Error('a committed withdrawal left the document as it was')
    return 'discarded once, then withdrew a past mutation and committed'
  })
  await check('tool-runs', async () => {
    if (!actions.some(action => action.id === 'toolRunStart')) skip('the kind declares no tool run')
    const done = []
    for (const verb of ['toolRunStart', 'toolRunPause', 'toolRunStep', 'toolRunResume', 'toolRunAbort', 'toolRunDismiss']) {
      try { await framework(server, record, row, verb) }
      catch (error) { throw new Error(`after ${done.join(', ') || 'nothing'}: ${verb}: ${error.code ?? ''} ${clip(error.message, 200)}`) }
      done.push(verb)
    }
    return done.join(', ')
  })
  await check('actions', async () => {
    if (!actions.length) skip('the kind declares no agent action')
    let exceeded = 0
    for (const action of actions) {
      if (record.actions[action.capabilityId]) continue
      if (exceeded >= 3) { record.actions[action.capabilityId] = {id: action.id, kind: action.kind, safe: action.safe, prepare: 'not-tried'}; continue }
      record.actions[action.capabilityId] = {id: action.id, kind: action.kind, safe: action.safe, prepare: 'ABORTED', detail: 'the harness process ended while it drove this action; the server answered nothing'}
      save()
      // history verbs are history_apply's; clipboard, history editing and tool runs have their own checks
      if (reservedActions.test(action.id) || /^toolRun/.test(action.id)) { record.actions[action.capabilityId] = {id: action.id, kind: action.kind, safe: action.safe, prepare: 'covered'}; continue }
      try { record.actions[action.capabilityId] = await drive(server, row, record, action) }
      catch (error) { record.actions[action.capabilityId] = {id: action.id, kind: action.kind, safe: action.safe, prepare: error.code ?? 'ERROR', detail: clip(error.message)} }
      const outcome = record.actions[action.capabilityId]
      exceeded = [outcome.prepare, outcome.invoke].includes('BUDGET_EXCEEDED') ? exceeded + 1 : 0
      save()
    }
    const outcomes = Object.values(record.actions)
    const wrong = value => ['unpublished', 'no-handler', 'ABORTED', 'ERROR', ...broken].includes(value)
    const waiting = outcomes.filter(item => needsHuman(item.prepare) || needsHuman(item.invoke) || needsHuman(item.detail))
    const failed = outcomes.filter(item => !waiting.includes(item) && !(reservedActions.test(item.id) && item.prepare === 'unpublished') && (wrong(item.prepare) || wrong(item.invoke)))
    if (failed.length) throw new Error(`${failed.length}/${outcomes.length} actions broken: ${failed.map(item => `${item.id} ${item.prepare}${item.invoke ? `/${item.invoke}` : ''}`).join(' ; ')}`)
    const late = outcomes.filter(item => [item.prepare, item.invoke].some(value => value === 'BUDGET_EXCEEDED' || value === 'not-tried'))
    if (late.length) throw Object.assign(new Error(`${late.length}/${outcomes.length} actions exceeded the budget or were not tried after three in a row: ${late.map(item => item.id).join(' ')}`), {budget: true})
    const invoked = outcomes.filter(item => item.invoke === 'ok').length
    if (waiting.length) throw humanNeeded(`${waiting.length}/${outcomes.length} actions need a human approval, ${invoked} invoked: ${waiting.map(item => item.id).join(' ')}`)
    const refused = outcomes.filter(item => item.invoke && item.invoke !== 'ok' || !['ok', 'view', 'unpublished'].includes(item.prepare)).length
    return `${outcomes.length} agent actions: ${invoked} invoked, ${outcomes.filter(item => !item.safe).length} prepared only (not safe to invoke), ${refused} refused the synthesized input with a typed error`
  })
  await check('valid-arguments', async () => {
    const driven = Object.values(record.actions).filter(item => !['covered', 'unpublished', 'view'].includes(item.prepare) && !needsHuman(item.prepare) && !needsHuman(item.invoke))
    if (!driven.length) skip('no action was driven with arguments')
    const refused = driven.filter(item => item.prepare !== 'ok' && !item.invoke || item.invoke && item.invoke !== 'ok')
    if (refused.length) throw new Error(`${refused.length}/${driven.length} actions refused arguments made from their own published schema: ${refused.map(item => `${item.id} ${item.invoke ?? item.prepare}: ${clip(item.detail ?? '', 120)}`).join(' ; ')}`)
    return `${driven.length} actions accept arguments of their published schema`
  })
  await check('durability-end', async () => {
    if (!acted) throw new Error('blocked: no edit was acknowledged, so nothing can be shown to survive')
    return durable()
  })
  const refused = async (label, codes, tool, args) => {
    try { await server.call(tool, args) }
    catch (error) {
      if (!codes.includes(error.code)) throw new Error(`${label}: refused with ${error.code}, not ${codes.join('/')}: ${clip(error.message, 200)}`)
      if (error.message.length < 20) throw new Error(`${label}: the refusal gives no reason`)
      return `${label} ${error.code}`
    }
    throw new Error(`${label}: accepted`)
  }
  await check('refusal', async () => {
    const results = []
    const some = actions.find(action => action.safe && action.kind === 'mutation')
    if (some) results.push(await refused('an unknown action', ['NOT_FOUND', 'INPUT_INVALID'], 'action_prepare', {capabilityId: `${row.owningPlugin}.${some.app}.harnessNoSuchAction`, target: {artifactRef: id, pluginId: row.owningPlugin, appId: some.app}, input: {}}))
    if (some) results.push(await refused('wrong arguments', ['INPUT_INVALID'], 'action_prepare', {capabilityId: some.capabilityId, target: {artifactRef: id, pluginId: row.owningPlugin, appId: some.app}, input: {harnessNoSuchArgument: [null]}}))
    const {revision} = await server.call('history_get', {artifactRef: id})
    results.push(await refused('a stale revision', ['REVISION_CONFLICT'], 'history_apply', {artifactRef: id, verb: 'undo', expectedRevision: {...revision, cursor: `stale-${revision.cursor}`}, idempotencyKey: `${id}-stale-${Date.now()}`}))
    return results.join(', ')
  })
  // the harness never approves: a destructive action must wait for a human and leave the document as it is
  await check('approval', async () => {
    const destructive = actions.filter(action => action.destructive && action.id !== 'setActiveExample' && !historyActions.test(action.id))
    if (!destructive.length) skip('the editor declares no destructive or external action')
    const failed = []
    for (const action of destructive.slice(0, 3)) {
      const before = await stamp(server, id)
      let answer
      try {
        const {inputSchema} = await server.call('capabilities_describe', {capabilityId: action.capabilityId})
        const {preparedHandle} = await server.call('action_prepare', {capabilityId: action.capabilityId, target: {artifactRef: id, pluginId: row.owningPlugin, appId: action.app}, input: await existingInput(server, id, inputSchema)})
        answer = (await server.call('action_invoke', {preparedActionHandle: preparedHandle})).status
      } catch (error) { answer = error.code }
      if (await stamp(server, id) !== before) throw new Error(`${action.id}: changed the document without an approval (${answer})`)
      if (needsHuman(answer)) return `${action.id} waits for a human and changed nothing`
      failed.push(`${action.id}: ${answer}`)
    }
    throw new Error(`no destructive action asked for approval: ${failed.join(' ; ')}`)
  })
  await check('stable-revision', async () => {
    const read = async () => {
      const {revision} = await server.call('history_get', {artifactRef: id})
      return {revision, rows: (await history(server, id)).entries}
    }
    const before = await read()
    await server.close()
    await server.call('artifact_open', {artifactId: id})
    const after = await read()
    if (!isDeepStrictEqual(before, after)) throw new Error(`reopening changed ${clip(before.revision)} → ${clip(after.revision)}${isDeepStrictEqual(before.rows, after.rows) ? '' : ' and the rows'}`)
    return clip(after.revision)
  })
  await check('time-limits', async () => {
    const calls = Object.values(record.checks).flatMap(entry => entry.calls ?? []).filter(call => !call.code)
    if (!calls.length) skip('no timed call was recorded')
    const over = Object.entries(timeLimits).flatMap(([tool, limit]) => {
      const worst = Math.max(0, ...calls.filter(call => call.tool === tool).map(call => call.seconds))
      return worst > limit ? [`${tool} ${worst} s > ${limit} s`] : []
    })
    if (over.length) throw new Error(over.join(', '))
    return `${calls.length} calls within their limits`
  })
  await check('typed', async () => {
    const violations = Object.entries(server.untyped)
    if (violations.length) throw new Error(violations.map(([tool, why]) => `${tool}: ${why}`).join(' ; '))
    if (!stand && !shapes) throw Object.assign(new Error('not run: no JSON Schema validator installed'), {notRun: true})
  })

  record.done = true
}

/** 📊️ One row per kind over every recorded result, then every failure in full. */
function table() {
  const records = readdirSync(out).filter(name => name.endsWith('.json')).sort().map(name => JSON.parse(readFileSync(join(out, name), 'utf8'))).filter(record => record.checks)
  const rows = records.map(record => [record.kind, ...checkNames.map(name => record.checks[name]?.status ?? '–')])
  const head = ['kind', ...checkNames]
  const totals = checkNames.map((name, index) => `- ${name}: ${['pass', 'fail', 'budget', 'approval', 'n/a', 'not-run'].map(status => `${rows.filter(cells => cells[index + 1] === status).length} ${status}`).join(', ')}`)
  const failures = records.flatMap(record => checkNames.filter(name => record.checks[name]?.status === 'fail').map(name => `- ${record.kind} · ${name}: ${record.checks[name].detail.replace(/\s+/g, ' ')}`))
  const over = records.flatMap(record => checkNames.filter(name => record.checks[name]?.status === 'budget').map(name => `- ${record.kind} · ${name} (${record.checks[name].seconds} s): ${record.checks[name].detail.replace(/\s+/g, ' ').slice(0, 300)}`))
  const calls = records.flatMap(record => Object.values(record.checks).flatMap(check => check.calls ?? []))
  const times = [...new Set(calls.map(call => call.tool))].sort().map(tool => { const seconds = calls.filter(call => call.tool === tool).map(call => call.seconds).sort((a, b) => a - b); return `| ${tool} | ${seconds.length} | ${seconds[Math.floor(seconds.length / 2)]} | ${seconds.at(-1)} |` })
  return [`${records.length}/${roster.artifactKinds.length} kinds`, '', ...[head, head.map(() => '---'), ...rows].map(cells => `| ${cells.join(' | ')} |`), '', '## Totals', ...totals, '', '## Failures', ...failures, '', '## Budget exceeded', ...over, '', '## Needs a human approval', ...records.flatMap(record => checkNames.filter(name => record.checks[name]?.status === 'approval').map(name => `- ${record.kind} · ${name}: ${record.checks[name].detail.replace(/\s+/g, ' ').slice(0, 300)}`)), '', '## Call seconds', '| tool | calls | median | longest |', '| --- | --- | --- | --- |', ...times, ''].join('\n')
}

const slugOf = row => row.artifactKind.replace(/[^A-Za-z0-9._-]/g, '-')
const recorded = row => {
  const path = [join(out, `${slugOf(row)}.json`), join(repoRoot, '.cache/native-mcp/safety/live-results', out.split('/').pop(), `${slugOf(row)}.json`)].find(existsSync)
  return path ? JSON.parse(readFileSync(path, 'utf8')) : undefined
}
const selected = roster.artifactKinds.filter(row => (!filter.length || filter.includes(row.owningPlugin) || filter.includes(row.artifactKind)) && (!options.failed || Object.values(recorded(row)?.checks ?? {}).some(value => value.status === 'fail')))
if (!selected.length) throw new Error(`no editor kind matches ${filter.join(' ')}${options.failed ? ' with a failure' : ''}`)
if (!options.gateway && !options['dry-run']) throw new Error('--gateway <binary> is required: the .mcp.json launcher may start builds')
mkdirSync(out, {recursive: true})
const stand = options['dry-run'] ? await dryServer(options['dry-run']) : undefined
const shapes = stand ? undefined : await outputShapes()
const fresh = stand || options.rerun || options.failed || filter.length > 0 && !options.resume
// every record is also kept outside the replicated tree, and read back from there when the tree lost it
const safety = join(repoRoot, '.cache/native-mcp/safety/live-results', out.split('/').pop())
mkdirSync(safety, {recursive: true})
// a heavy link of the model wave runs alone: no gateway beside it
const heavyLink = () => {
  try { const pid = Number(readFileSync(join(repoRoot, '.cache/native-mcp/heavy-link.lock'), 'utf8').split(' ')[0]); process.kill(pid, 0); return true }
  catch { return false }
}
for (const row of selected) {
  while (!stand && heavyLink()) await new Promise(done => setTimeout(done, 15000))
  const slug = slugOf(row)
  const path = join(out, `${slug}.json`)
  const folder = join(out, 'space', slug)
  let record = fresh ? undefined : recorded(row)
  if (!record?.checks || ['create', 'open'].some(name => record.checks[name] && record.checks[name].status !== 'pass')) {
    rmSync(folder, {recursive: true, force: true})
    record = {kind: row.artifactKind, artifactId: `live-${slug}`.slice(0, 128), checks: {}, actions: {}}
  }
  if (record.done) continue
  console.log(`${row.artifactKind} (${row.owningPlugin})`)
  mkdirSync(folder, {recursive: true})
  const server = stand ?? liveServer(folder, join(out, `${slug}.log`), record.artifactId, shapes)
  if (record.checks.create?.status === 'pass') server.resume()
  const save = () => { const text = JSON.stringify(record, null, 1); write(path, text); write(join(safety, `${slug}.json`), text) }
  try { await journey(server, row, record, save) }
  catch (error) { record.checks.harness = {status: 'fail', detail: clip(error.stack, 900)}; console.log(`  harness: ${clip(error.message, 200)}`) }
  finally { save(); await server.close() }
  write(join(out, 'table.md'), table())
}
write(join(out, 'table.md'), table())
console.log(`${join(out, 'table.md')}`)
if (stand && !stand.validator) console.log('input schemas not run: no JSON Schema validator installed')
else if (stand) console.log(stand.violations.size ? `SCHEMA VIOLATIONS\n${[...stand.violations].map(([what, args]) => `${what} ${args}`).join('\n')}` : 'every call fits its published input schema')
process.exit(stand?.violations.size ? 1 : 0)
