import { readFile, writeFile, access } from 'node:fs/promises';
const changes = [
  {
    "file": "🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/🟦️.ts",
    "from": "  | { readonly kind: \"segmented-download\"; readonly operationId: string }",
    "to": "  | { readonly kind: \"selected-media-export\"; readonly bytes: readonly number[] }\n  | { readonly kind: \"segmented-download\"; readonly operationId: string }"
  },
  {
    "file": "🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/🟦️.ts",
    "from": "  readonly mountedDownloadReceipt?: BrowserActorMountedDownloadReceiptV1;",
    "to": "  readonly mountedDownloadReceipt?: BrowserActorMountedDownloadReceiptV1;\n  readonly selectedMediaFrame?: readonly number[];"
  },
  {
    "file": "🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/🟦️.ts",
    "from": "  const record = object(value, \"browserActorAction.payload\", [\"bytes\", \"kind\"]);\n  if (record.kind !== \"ui-intent\"",
    "to": "  const record = object(value, \"browserActorAction.payload\", [\"bytes\", \"kind\"]);\n  if (record.kind === \"selected-media-export\") { const frame = bytes(record.bytes, \"browserActorAction.payload.bytes\", 16384); if (!frame.length) throw new Error(\"browserActorAction.payload.bytes: empty\"); return { kind: record.kind, bytes: frame }; }\n  if (record.kind !== \"ui-intent\""
  },
  {
    "file": "🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/🟦️.ts",
    "from": "\"mountedDownloadReceipt\", \"windowSelectionReceipt\"]",
    "to": "\"mountedDownloadReceipt\", \"windowSelectionReceipt\", \"selectedMediaFrame\"]"
  },
  {
    "file": "🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/🟦️.ts",
    "from": "  let downloadChunk: BrowserActorActionResultV1[\"downloadChunk\"];",
    "to": "  const selectedMediaFrame = source.selectedMediaFrame === undefined ? undefined : bytes(source.selectedMediaFrame, \"browserActorActionResult.selectedMediaFrame\", 16384);\n  if (selectedMediaFrame !== undefined && (!selectedMediaFrame.length || source.outcome !== \"guest-applied\" || mutationCount !== 0 || commit !== null || started !== undefined || originalMediaReceipt !== undefined || source.downloadChunk !== undefined || mountedDownloadReceipt !== undefined || windowSelectionReceipt !== undefined || hostEffects.length !== 0 || historyPatches.length !== 0)) throw new Error(\"browserActorActionResult.selectedMediaFrame: invalid publication\");\n  let downloadChunk: BrowserActorActionResultV1[\"downloadChunk\"];"
  },
  {
    "file": "🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/🟦️.ts",
    "from": "    ...(mountedDownloadReceipt === undefined ? {} : { mountedDownloadReceipt }),",
    "to": "    ...(mountedDownloadReceipt === undefined ? {} : { mountedDownloadReceipt }),\n    ...(selectedMediaFrame === undefined ? {} : { selectedMediaFrame }),"
  },
  {
    "file": "🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/📮️requests/🟦️.ts",
    "from": "import type { ActionInvocation, CommandInvocation, UiIntent, PluginViewState }",
    "to": "import { decodeAppCommand, decodeAppFrame, encodeAppCommand, encodeAppFrame } from \"@semio-tech/framework/app-channel\";\nimport type { AppCommandValue, AppFrameValue, MediaExportAttachment, MediaExportHandle } from \"@semio-tech/framework/wire-contracts\";\nimport type { ActionInvocation, CommandInvocation, UiIntent, PluginViewState }"
  },
  {
    "file": "🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/📮️requests/🟦️.ts",
    "from": "  /** 📊️ Requests not yet settled: the waiting queue plus the one in flight. */",
    "to": "  /** 📎️ Gives one owner a bounded selected-export port without exposing raw app commands. */\n  selectedMediaPort(owner: Omit<BrowserActorActionOwnerV1, \"actionSequence\">) {\n    const invoke = async (command: (seq: bigint) => AppCommandValue): Promise<AppFrameValue> => {\n      const result = await this.dispatchRequest(actionSequence => parseBrowserActorActionRequestV1({ ...owner, actionSequence, kind: \"browser-actor-action\", payload: { kind: \"selected-media-export\", bytes: Array.from(encodeAppCommand(command(BigInt(actionSequence)))) } }));\n      if (!result.selectedMediaFrame) throw new Error(\"selected-media.frame-missing\");\n      const frame = decodeAppFrame(Uint8Array.from(result.selectedMediaFrame));\n      if (\"Error\" in frame) throw new Error(\"selected-media.producer-fault\");\n      return frame;\n    };\n    const check = (instance: number) => { if (instance !== owner.instanceId) throw new Error(\"selected-media.actor-owner\"); };\n    return {\n      readAppDocumentIdentity: async (instance: number) => { check(instance); const frame = await invoke(seq => ({ ReadDocumentIdentity: { seq } })); if (!(\"DocumentIdentity\" in frame)) throw new Error(\"selected-media.frame\"); return frame.DocumentIdentity.identity; },\n      submitMediaExport: async (instance: number, port: string, document: string, revision: bigint, attachment?: MediaExportAttachment | null) => { check(instance); if (!port || !attachment) throw new Error(\"selected-media.request\"); const frame = await invoke(seq => ({ SubmitMediaExport: { seq, port, expected_parent_document_id: document, expected_base_revision: revision, checkpoint_id: null, attachment } })); if (!(\"MediaExportSubmitted\" in frame)) throw new Error(\"selected-media.frame\"); return frame.MediaExportSubmitted.handle; },\n      pollMediaExport: async (instance: number, handle: MediaExportHandle) => { check(instance); const frame = await invoke(seq => ({ PollMediaExport: { seq, handle } })); if (!(\"MediaExportStatus\" in frame)) throw new Error(\"selected-media.frame\"); const { in_reply_to, ...status } = frame.MediaExportStatus; return status; },\n      takeMediaExportChunk: async (instance: number, handle: MediaExportHandle) => { check(instance); const frame = await invoke(seq => ({ TakeMediaExportChunk: { seq, handle } })); if (!(\"MediaExportChunk\" in frame)) throw new Error(\"selected-media.frame\"); return { handle: frame.MediaExportChunk.handle, data: Uint8Array.from(frame.MediaExportChunk.data), terminal: frame.MediaExportChunk.terminal }; },\n      cancelMediaExport: async (instance: number, handle: MediaExportHandle) => { check(instance); const frame = await invoke(seq => ({ CancelMediaExport: { seq, handle } })); if (!(\"Done\" in frame)) throw new Error(\"selected-media.frame\"); },\n    };\n  }\n\n  /** 📊️ Requests not yet settled: the waiting queue plus the one in flight. */"
  },
  {
    "file": "🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/📮️requests/🟦️.ts",
    "from": "      const mounted = result.mountedDownloadReceipt;",
    "to": "      if (payload.kind === \"selected-media-export\") {\n        if (!result.selectedMediaFrame) return false;\n        try {\n          const bytes = Uint8Array.from(result.selectedMediaFrame), frame = decodeAppFrame(bytes), canonical = encodeAppFrame(frame);\n          if (bytes.length !== canonical.length || bytes.some((byte, i) => byte !== canonical[i])) return false;\n          const request = decodeAppCommand(Uint8Array.from(payload.bytes));\n          const requestBody = Object.values(request)[0] as { seq: bigint | number };\n          if (BigInt(requestBody.seq) !== BigInt(current.request.actionSequence)) return false;\n          const expected = \"ReadDocumentIdentity\" in request ? \"DocumentIdentity\" : \"SubmitMediaExport\" in request && request.SubmitMediaExport.attachment !== null && request.SubmitMediaExport.checkpoint_id === null && request.SubmitMediaExport.port.length > 0 ? \"MediaExportSubmitted\" : \"PollMediaExport\" in request ? \"MediaExportStatus\" : \"TakeMediaExportChunk\" in request ? \"MediaExportChunk\" : \"CancelMediaExport\" in request ? \"Done\" : null;\n          if (expected === null || (!(expected in frame) && !(\"Error\" in frame))) return false;\n          const body = Object.values(frame)[0] as { in_reply_to: bigint | number | null };\n          if (body.in_reply_to === null || BigInt(body.in_reply_to) !== BigInt(current.request.actionSequence)) return false;\n        } catch { return false; }\n      } else if (result.selectedMediaFrame !== undefined) return false;\n      const mounted = result.mountedDownloadReceipt;"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛫️spawned-session/🟢️request-service-operation/🟦️.ts",
    "from": "    const captured = core.captureEffectOwner(entry.session, core.captureDialogOrigin(shellStateRef.current.pluginRuntime.session), inputSeq);",
    "to": "    const captured = core.captureEffectOwner(entry.session, core.captureDialogOrigin(shellStateRef.current.pluginRuntime.session), inputSeq);\n    const selectedPort = (retiring = false) => {\n      const store = retained.windows.get(identity.windowKindId);\n      if ((!retiring && !current()) || store === undefined) throw new Error(\"selected-media.owner-retired\");\n      return retained.actions.selectedMediaPort({ scope: retained.scope, verifiedSurfaceId: retained.verifiedSurfaceId, activationGeneration: retained.activationGeneration, appChannelVersion: BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION, instanceId: identity.instanceId, surfaceRevision: store.getRevisionSnapshot() });\n    };"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛫️spawned-session/🟢️request-service-operation/🟦️.ts",
    "from": "        current,\n        takeSegmentedDownloadChunk:",
    "to": "        current,\n        selectedMediaPort: {\n          readAppDocumentIdentity: async instance => { const result = await selectedPort().readAppDocumentIdentity(instance); if (!current()) throw new Error(\"selected-media.owner-retired\"); return result; },\n          submitMediaExport: async (instance, port, document, revision, attachment) => { const result = await selectedPort().submitMediaExport(instance, port, document, revision, attachment); if (!current()) { await selectedPort(true).cancelMediaExport(instance, result); throw new Error(\"selected-media.owner-retired\"); } return result; },\n          pollMediaExport: async (instance, handle) => { const result = await selectedPort().pollMediaExport(instance, handle); if (!current()) throw new Error(\"selected-media.owner-retired\"); return result; },\n          takeMediaExportChunk: async (instance, handle) => { const result = await selectedPort().takeMediaExportChunk(instance, handle); if (!current()) throw new Error(\"selected-media.owner-retired\"); return result; },\n          cancelMediaExport: async (instance, handle) => { await selectedPort(true).cancelMediaExport(instance, handle); },\n        } satisfies ReturnType<typeof selectedPort>,\n        takeSegmentedDownloadChunk:"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🎯️action-handoff/🧬️schema/🔣️.json",
    "from": "    \"clipboardEffectBytes\": {",
    "to": "    \"selectedMediaBytes\": {\n      \"type\": \"array\",\n      \"minItems\": 1,\n      \"maxItems\": 16384,\n      \"items\": { \"type\": \"integer\", \"minimum\": 0, \"maximum\": 255 }\n    },\n    \"clipboardEffectBytes\": {"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🎯️action-handoff/🧬️schema/🔣️.json",
    "from": "    \"payload\": {\n      \"oneOf\": [",
    "to": "    \"payload\": {\n      \"oneOf\": [\n        { \"type\": \"object\", \"additionalProperties\": false, \"required\": [\"kind\", \"bytes\"], \"properties\": { \"kind\": { \"const\": \"selected-media-export\" }, \"bytes\": { \"$ref\": \"#/definitions/selectedMediaBytes\" } } },"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🎯️action-handoff/🧬️schema/🔣️.json",
    "from": "            \"mountedDownloadReceipt\": {\n              \"$ref\": \"#/definitions/mountedDownloadReceipt\"\n            },",
    "to": "            \"mountedDownloadReceipt\": {\n              \"$ref\": \"#/definitions/mountedDownloadReceipt\"\n            },\n            \"selectedMediaFrame\": { \"$ref\": \"#/definitions/selectedMediaBytes\" },"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🎯️action-handoff/🧬️schema/🔣️.json",
    "from": "          \"allOf\": [\n            {\n              \"if\": {\n                \"properties\": {\n                  \"mountedDownloadReceipt\": {}",
    "to": "          \"allOf\": [\n            { \"if\": { \"required\": [\"selectedMediaFrame\"], \"properties\": { \"selectedMediaFrame\": {} } }, \"then\": { \"not\": { \"anyOf\": [{ \"required\": [\"started\"], \"properties\": { \"started\": {} } }, { \"required\": [\"downloadChunk\"], \"properties\": { \"downloadChunk\": {} } }, { \"required\": [\"originalMediaReceipt\"], \"properties\": { \"originalMediaReceipt\": {} } }, { \"required\": [\"mountedDownloadReceipt\"], \"properties\": { \"mountedDownloadReceipt\": {} } }, { \"required\": [\"windowSelectionReceipt\"], \"properties\": { \"windowSelectionReceipt\": {} } }] }, \"properties\": { \"outcome\": { \"const\": \"guest-applied\" }, \"mutationCount\": { \"const\": 0 }, \"commit\": { \"type\": \"null\" }, \"hostEffects\": { \"type\": \"array\", \"maxItems\": 0 }, \"historyPatches\": { \"type\": \"array\", \"maxItems\": 0 } } } },\n            {\n              \"if\": {\n                \"properties\": {\n                  \"mountedDownloadReceipt\": {}"
  },
  {
    "file": "🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/🟦️.ts",
    "from": "  if (record.operationCompletion !== undefined && record.operationCompletion !== true) throw new Error(\"browserActorAction.operationCompletion: invalid\");",
    "to": "  if (record.operationCompletion !== undefined && (record.operationCompletion !== true || body.kind !== \"app-command\")) throw new Error(\"browserActorAction.operationCompletion: invalid\");"
  },
  {
    "file": "🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/📮️requests/🧪️tests/selected-media.test.ts",
    "create": "import { expect, test } from \"bun:test\";\nimport { readFileSync } from \"node:fs\";\nimport Ajv from \"ajv\";\nimport { encodeAppFrame } from \"@semio-tech/framework/app-channel\";\nimport { BrowserActorActionMailboxV1 } from \"../🟦️.ts\";\n\nconst root = \"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🎯️action-handoff\";\nconst base = JSON.parse(readFileSync(root + \"/🧪️tests/🧫️fixtures/🔣️.json\", \"utf8\"));\nconst schema = JSON.parse(readFileSync(root + \"/🧬️schema/🔣️.json\", \"utf8\"));\n\ntest(\"selected media mailbox admits only its canonical, exactly correlated response\", async () => {\n  const { kind, payload, actionSequence, ...owner } = base.request;\n  let sent: any;\n  const mailbox = new BrowserActorActionMailboxV1(request => { sent = request; });\n  try {\n    const pending = mailbox.selectedMediaPort(owner).readAppDocumentIdentity(owner.instanceId);\n    const requestValid = new Ajv({ strict: true }).compile({ ...schema, $ref: \"#/definitions/request\" });\n    const resultValid = new Ajv({ strict: true }).compile({ ...schema, $ref: \"#/definitions/result\" });\n    expect(requestValid(sent)).toBe(true);\n    expect(sent.payload.kind).toBe(\"selected-media-export\");\n    expect(requestValid({ ...sent, payload: { ...sent.payload, bytes: Array(16385).fill(0) } })).toBe(false);\n    const identity = { app_instance_id: owner.instanceId, parent_document_id: \"doc\", base_revision: 9n };\n    const reply = (seq: bigint) => Array.from(encodeAppFrame({ DocumentIdentity: { in_reply_to: seq, identity } }));\n    const result = { ...base.acknowledged, ...owner, actionSequence: sent.actionSequence, mutationCount: 0, commit: null, selectedMediaFrame: reply(BigInt(sent.actionSequence)) };\n    expect(resultValid(result)).toBe(true);\n    expect(resultValid({ ...result, selectedMediaFrame: Array(16385).fill(0) })).toBe(false);\n    expect(resultValid({ ...result, started: { operationId: \"1\", generation: \"1\" } })).toBe(false);\n    expect(mailbox.settle({ ...result, selectedMediaFrame: reply(BigInt(sent.actionSequence + 1)) })).toBe(false);\n    expect(mailbox.settle({ ...result, selectedMediaFrame: [...result.selectedMediaFrame, 0] })).toBe(false);\n    expect(mailbox.settle({ ...result, activationGeneration: \"42\" })).toBe(false);\n    expect(mailbox.settle(result)).toBe(true);\n    expect(await pending).toEqual(identity);\n  } finally { mailbox.close(\"done\"); }\n});\n"
  }
];
const outputs = new Map();
for (const c of changes) {
 if (c.create !== undefined) { try { await access(c.file); throw Error('new file already exists: ' + c.file); } catch (error) { if (error.code !== 'ENOENT') throw error; } }
 let s = c.create !== undefined ? c.create : outputs.get(c.file) ?? await readFile(c.file, 'utf8');
 if (c.append !== undefined) s += c.append;
 else if (c.from !== undefined) { const i = s.indexOf(c.from); if (i < 0 || s.indexOf(c.from, i + c.from.length) >= 0) throw Error('anchor missing or ambiguous: ' + c.file + ' ' + c.from); s = s.slice(0, i) + c.to + s.slice(i + c.from.length); }
 outputs.set(c.file, s);
}
if (process.argv.includes('--apply') && !process.argv.includes('--check')) for (const [file, text] of outputs) await writeFile(file, text);
console.log('Validated ' + changes.length + ' anchors in ' + outputs.size + ' files');
