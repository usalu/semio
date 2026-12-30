import { readFile, writeFile, access } from 'node:fs/promises';
const changes = [
  {
    "file": "🧰️framework/🔨️modules/🪢️wire-contracts/🟦️.ts",
    "from": "export type MediaExportState =",
    "to": "export type MediaExportAttachment = { readonly kind: \"attachment\"; readonly id: string; readonly canonicalRevision: readonly number[] };\nexport type MediaExportState ="
  },
  {
    "file": "🧰️framework/🔨️modules/🪢️wire-contracts/🟦️.ts",
    "from": "readonly checkpoint_id: string | null } }",
    "to": "readonly checkpoint_id: string | null; readonly attachment: MediaExportAttachment | null } }"
  },
  {
    "file": "🧰️framework/🔨️modules/🧾️app-channel/🎛️command-codec/🟦️.ts",
    "from": "type AppCommandValue, type MediaExportHandle",
    "to": "type AppCommandValue, type MediaExportAttachment, type MediaExportHandle"
  },
  {
    "file": "🧰️framework/🔨️modules/🧾️app-channel/🎛️command-codec/🟦️.ts",
    "from": "    if(cmd.SubmitMediaExport.checkpoint_id!==null)writeStr(out,cmd.SubmitMediaExport.checkpoint_id);",
    "to": "    if(cmd.SubmitMediaExport.checkpoint_id!==null)writeStr(out,cmd.SubmitMediaExport.checkpoint_id);\n    writeMediaAttachment(out, cmd.SubmitMediaExport.attachment, cmd.SubmitMediaExport.checkpoint_id);"
  },
  {
    "file": "🧰️framework/🔨️modules/🧾️app-channel/🎛️command-codec/🟦️.ts",
    "from": "    case APP_COMMAND_TAGS.SubmitMediaExport:\n      return exactMediaExportFrame(bytes, pos, { SubmitMediaExport: { seq: readVarintU64Exact(bytes, pos), port: readStr(bytes, pos), expected_parent_document_id: readStr(bytes, pos), expected_base_revision: readVarintU64Exact(bytes, pos), checkpoint_id:readCheckpointSelection(bytes,pos) } });",
    "to": "    case APP_COMMAND_TAGS.SubmitMediaExport: {\n      const seq = readVarintU64Exact(bytes, pos), port = readStr(bytes, pos), expected_parent_document_id = readStr(bytes, pos), expected_base_revision = readVarintU64Exact(bytes, pos), checkpoint_id = readCheckpointSelection(bytes, pos);\n      const attachment = readMediaAttachment(bytes, pos, checkpoint_id);\n      return exactMediaExportFrame(bytes, pos, { SubmitMediaExport: { seq, port, expected_parent_document_id, expected_base_revision, checkpoint_id, attachment } });\n    }"
  },
  {
    "file": "🧰️framework/🔨️modules/🧾️app-channel/🎛️command-codec/🟦️.ts",
    "append": "\nfunction writeMediaAttachment(out: number[], attachment: MediaExportAttachment | null, checkpoint: string | null): void {\n  if (attachment === null) { out.push(0); return; }\n  if (checkpoint !== null || attachment.kind !== \"attachment\") throw new Error(\"media export: invalid attachment selector\");\n  const encoded = new TextEncoder().encode(attachment.id);\n  if (encoded.length === 0 || encoded.length > 4096 || new TextDecoder(\"utf-8\", { fatal: true, ignoreBOM: true }).decode(encoded) !== attachment.id) throw new Error(\"media export: attachment identity limit\");\n  if (attachment.canonicalRevision.length !== 32 || attachment.canonicalRevision.some(byte => !Number.isInteger(byte) || byte < 0 || byte > 255)) throw new Error(\"media export: invalid canonical revision\");\n  out.push(1);\n  writeBytes(out, Array.from(encoded));\n  out.push(...attachment.canonicalRevision);\n}\n\nfunction readMediaAttachment(bytes: Uint8Array, pos: [number], checkpoint: string | null): MediaExportAttachment | null {\n  const tag = bytes[pos[0]++];\n  if (tag === 0) return null;\n  if (tag !== 1 || checkpoint !== null) throw new Error(\"media export: invalid attachment selector\");\n  const encoded = readBytes(bytes, pos);\n  if (encoded.length === 0 || encoded.length > 4096) throw new Error(\"media export: attachment identity limit\");\n  const id = new TextDecoder(\"utf-8\", { fatal: true, ignoreBOM: true }).decode(new Uint8Array(encoded));\n  const canonicalRevision = Array.from(bytes.subarray(pos[0], pos[0] + 32));\n  if (canonicalRevision.length !== 32) throw new Error(\"media export: truncated canonical revision\");\n  pos[0] += 32;\n  return { kind: \"attachment\", id, canonicalRevision };\n}\n"
  },
  {
    "file": "🧰️framework/🔨️modules/🧾️app-channel/🎬️media-commands/🟦️.ts",
    "from": "AppFrameValue, MediaExportHandle",
    "to": "AppFrameValue, MediaExportAttachment, MediaExportHandle"
  },
  {
    "file": "🧰️framework/🔨️modules/🧾️app-channel/🎬️media-commands/🟦️.ts",
    "from": "checkpointId: string | null = null): Promise<AppFrameValue[]>",
    "to": "checkpointId: string | null = null, attachment: MediaExportAttachment | null = null): Promise<AppFrameValue[]>"
  },
  {
    "file": "🧰️framework/🔨️modules/🧾️app-channel/🎬️media-commands/🟦️.ts",
    "from": "checkpoint_id:checkpointId }",
    "to": "checkpoint_id:checkpointId, attachment }"
  },
  {
    "file": "🧰️framework/🔨️modules/🧾️app-channel/🟦️.ts",
    "from": "DocumentArchivePack, MediaExportHandle",
    "to": "DocumentArchivePack, MediaExportAttachment, MediaExportHandle"
  },
  {
    "file": "🧰️framework/🔨️modules/🧾️app-channel/🟦️.ts",
    "from": "checkpointId: string | null = null): Promise<AppFrameValue[]>",
    "to": "checkpointId: string | null = null, attachment: MediaExportAttachment | null = null): Promise<AppFrameValue[]>"
  },
  {
    "file": "🧰️framework/🔨️modules/🧾️app-channel/🟦️.ts",
    "from": "this.media.submitMediaExport(port, parentDocumentId, revision, checkpointId)",
    "to": "this.media.submitMediaExport(port, parentDocumentId, revision, checkpointId, attachment)"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📖️snapshot-read/🎭️actor/🟦️.ts",
    "from": "checkpoint_id:checkpointId}}",
    "to": "checkpoint_id:checkpointId,attachment:null}}"
  },
  {
    "file": "🧰️framework/🔨️modules/🧾️app-channel/🎬️media-commands/checkpoint-forwarding.test.ts",
    "from": "9007199254740993n, \"checkpoint-港\");\n    await client.submitMediaExport",
    "to": "9007199254740993n, \"checkpoint-港\", null);\n    await client.submitMediaExport"
  },
  {
    "file": "🧰️framework/🔨️modules/🧾️app-channel/🎬️media-commands/checkpoint-forwarding.test.ts",
    "from": "\"doc-α\", 9n, null);",
    "to": "\"doc-α\", 9n, null, null);"
  },
  {
    "file": "🧰️framework/🔨️modules/🧾️app-channel/🎬️media-commands/checkpoint-forwarding.test.ts",
    "from": "checkpoint_id: \"checkpoint-港\" }",
    "to": "checkpoint_id: \"checkpoint-港\", attachment: null }"
  },
  {
    "file": "🧰️framework/📦️packages/🟦️typescript/🪢️wire-contracts/🟦️.ts",
    "from": "DocumentArchivePack, MediaExportHandle",
    "to": "DocumentArchivePack, MediaExportAttachment, MediaExportHandle"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎬️media/🚚️lifecycle/🟦️.ts",
    "from": "import type { MediaExportHandle, MediaExportStatus }",
    "to": "import type { MediaExportAttachment } from \"@semio-tech/framework/wire-contracts\";\nimport type { MediaExportHandle, MediaExportStatus }"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎬️media/🚚️lifecycle/🟦️.ts",
    "from": "parentDocumentId: string, revision: bigint) => Promise<MediaExportHandle>",
    "to": "parentDocumentId: string, revision: bigint, attachment?: MediaExportAttachment | null) => Promise<MediaExportHandle>"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎬️media/🚚️lifecycle/🟦️.ts",
    "from": "  readonly outputPort: string;\n  readonly mediaType: string;",
    "to": "  readonly outputPort: string;\n  readonly attachment?: MediaExportAttachment | null;\n  readonly mediaType: string;"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎬️media/🚚️lifecycle/🟦️.ts",
    "from": "operation.parentDocumentId, operation.revision);",
    "to": "operation.parentDocumentId, operation.revision, ...(operation.attachment ? [operation.attachment] as const : []));"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎬️media/📡️channel/🟦️.ts",
    "from": "submitMediaExport: async (instanceId, port, parentDocumentId, revision) =>",
    "to": "submitMediaExport: async (instanceId, port, parentDocumentId, revision, attachment) =>"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎬️media/📡️channel/🟦️.ts",
    "from": "submitMediaExport(port, parentDocumentId, revision),",
    "to": "submitMediaExport(port, parentDocumentId, revision, null, attachment ?? null),"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/📦️document-pack-wire-adapter/🟦️.tsx",
    "from": "checkpoint_id: null }",
    "to": "checkpoint_id: null, attachment: null }"
  },
  {
    "file": "🧰️framework/🔨️modules/🧾️app-channel/🎛️command-codec/selected-media.test.ts",
    "create": "import { describe, expect, it } from \"vitest\";\nimport { decodeAppCommand, encodeAppCommand } from \"./🟦️.ts\";\nimport type { AppCommandValue } from \"../../🪢️wire-contracts/🟦️.ts\";\n\nconst revision = Array.from({ length: 32 }, (_, i) => i);\nconst command = (attachment: { kind: \"attachment\"; id: string; canonicalRevision: readonly number[] } | null, checkpoint_id: string | null = null): AppCommandValue => ({ SubmitMediaExport: { seq: 1n, port: \"p\", expected_parent_document_id: \"d\", expected_base_revision: 2n, checkpoint_id, attachment } });\nconst prefix = [37, 1, 1, 112, 1, 100, 2, 0];\n\ndescribe(\"selected media command\", () => {\n  it(\"matches the independent binary vectors for ordinary and Unicode requests\", () => {\n    const ordinary = command(null);\n    expect(Array.from(encodeAppCommand(ordinary))).toEqual([...prefix, 0]);\n    const selected = command({ kind: \"attachment\", id: \"港\", canonicalRevision: revision });\n    const bytes = [...prefix, 1, 3, 230, 184, 175, ...revision];\n    expect(Array.from(encodeAppCommand(selected))).toEqual(bytes);\n    expect(decodeAppCommand(new Uint8Array(bytes))).toEqual(selected);\n    expect(decodeAppCommand(encodeAppCommand(ordinary))).toEqual(ordinary);\n  });\n  it(\"matches the shared high-u64 and complete canonical revision vector\", () => {\n    const canonicalRevision = [0, 32, 0, 0, 0, 0, 0, 1, ...Array.from({ length: 24 }, (_, i) => 128 + i)];\n    const value: AppCommandValue = { SubmitMediaExport: { seq: 9007199254740993n, port: \"pdf.attachment\", expected_parent_document_id: \"doc-α\", expected_base_revision: 9007199254740993n, checkpoint_id: null, attachment: { kind: \"attachment\", id: \"note-港\", canonicalRevision } } };\n    const hex = \"2581808080808080100e7064662e6174746163686d656e7406646f632dceb181808080808080100001086e6f74652de6b8af0020000000000001808182838485868788898a8b8c8d8e8f9091929394959697\";\n    const bytes = Uint8Array.from(hex.match(/../g)!, pair => parseInt(pair, 16));\n    expect(encodeAppCommand(value)).toEqual(bytes);\n    expect(decodeAppCommand(bytes)).toEqual(value);\n    const changed = bytes.slice(); changed[changed.length - 1] = 255;\n    const expected = structuredClone(value);\n    if (\"SubmitMediaExport\" in expected && expected.SubmitMediaExport.attachment) (expected.SubmitMediaExport.attachment.canonicalRevision as number[])[31] = 255;\n    expect(decodeAppCommand(changed)).toEqual(expected);\n  });\n  it(\"rejects malformed, truncated and out-of-policy selectors\", () => {\n    for (const suffix of [[], [2], [1, 0, ...revision], [1, 1, 255, ...revision], [1, 3, 230, 184], [1, 1, 65, ...revision.slice(1)], [0, 0]]) expect(() => decodeAppCommand(new Uint8Array([...prefix, ...suffix]))).toThrow();\n    for (const id of [\"\", \"a\".repeat(4097), \"\\ud800\"]) expect(() => encodeAppCommand(command({ kind: \"attachment\", id, canonicalRevision: revision }))).toThrow();\n    expect(() => encodeAppCommand(command({ kind: \"attachment\", id: \"ok\", canonicalRevision: [256, ...revision.slice(1)] }))).toThrow();\n    expect(() => encodeAppCommand(command({ kind: \"attachment\", id: \"ok\", canonicalRevision: revision }, \"checkpoint\"))).toThrow();\n    expect(() => decodeAppCommand(new Uint8Array([37, 1, 1, 112, 1, 100, 2, 1, 1, 99, 1, 1, 65, ...revision]))).toThrow();\n    const bom = command({ kind: \"attachment\", id: \"\\ufeff港\", canonicalRevision: revision });\n    expect(decodeAppCommand(encodeAppCommand(bom))).toEqual(bom);\n    const max = command({ kind: \"attachment\", id: \"é\".repeat(2048), canonicalRevision: revision });\n    expect(decodeAppCommand(encodeAppCommand(max))).toEqual(max);\n  });\n});\n"
  },
  {
    "file": "🧰️framework/🔨️modules/🧾️app-channel/🎬️media-commands/checkpoint-forwarding.test.ts",
    "from": "  it(\"reaches the real media command ledger intact\", async () => {",
    "to": "  it(\"forwards a selected attachment with its complete canonical revision\", async () => {\n    const send = vi.fn().mockResolvedValue([]);\n    const media = new MediaCommands({ nextSeq: () => 11, send } as never);\n    const client = Object.create(AppChannelClient.prototype) as AppChannelClient;\n    Object.defineProperty(client, \"media\", { value: media });\n    const attachment = { kind: \"attachment\" as const, id: \"港/📎\", canonicalRevision: Array.from({ length: 32 }, (_, i) => i) };\n    await client.submitMediaExport(\"artifact:attachment\", \"doc-α\", 9n, null, attachment);\n    expect(send).toHaveBeenCalledWith({ SubmitMediaExport: { seq: 11n, port: \"artifact:attachment\", expected_parent_document_id: \"doc-α\", expected_base_revision: 9n, checkpoint_id: null, attachment } });\n  });\n  it(\"reaches the real media command ledger intact\", async () => {"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎬️media/🌐️browser/🟦️.ts",
    "from": "import type { MediaExportHandle, MediaExportStatus }",
    "to": "import type { MediaExportAttachment } from \"@semio-tech/framework/wire-contracts\";\nimport type { MediaExportHandle, MediaExportStatus }"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎬️media/🌐️browser/🟦️.ts",
    "from": "commandBytes: 8192",
    "to": "commandBytes: 32768"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎬️media/🌐️browser/🟦️.ts",
    "from": "{ readonly operation: \"submit\" }",
    "to": "{ readonly operation: \"submit\"; readonly attachment?: MediaExportAttachment }"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎬️media/🌐️browser/🟦️.ts",
    "from": "const fields = command.operation === \"submit\" ? [\"kind\", \"lifecycle\", \"requestId\", \"slotToken\", \"operation\"] :",
    "to": "const fields = command.operation === \"submit\" ? [\"kind\", \"lifecycle\", \"requestId\", \"slotToken\", \"operation\", ...(Object.hasOwn(command, \"attachment\") ? [\"attachment\"] : [])] :"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎬️media/🌐️browser/🟦️.ts",
    "from": "    if (command.operation !== \"submit\") {\n      const handle = command.handle;",
    "to": "    if (command.operation === \"submit\" && Object.hasOwn(command, \"attachment\")) {\n      const value = command.attachment;\n      if (!value || typeof value !== \"object\" || !exact(value as unknown as Record<string, unknown>, [\"kind\", \"id\", \"canonicalRevision\"]) || value.kind !== \"attachment\" || typeof value.id !== \"string\") throw new Error(\"browser-media.attachment\");\n      const encoded = new TextEncoder().encode(value.id);\n      if (!encoded.length || encoded.length > 4096 || new TextDecoder(\"utf-8\", { fatal: true, ignoreBOM: true }).decode(encoded) !== value.id || !Array.isArray(value.canonicalRevision) || value.canonicalRevision.length !== 32 || value.canonicalRevision.some(byte => !Number.isInteger(byte) || byte < 0 || byte > 255)) throw new Error(\"browser-media.attachment\");\n    }\n    if (command.operation !== \"submit\") {\n      const handle = command.handle;"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎬️media/🌐️browser/🟦️.ts",
    "from": "slot.parentDocumentId, BigInt(slot.props.revision));",
    "to": "slot.parentDocumentId, BigInt(slot.props.revision), ...(command.attachment ? [command.attachment] as const : []));"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🚚️browser-frame-transport/🟦️.ts",
    "from": "submitMediaExport: async (instanceId, port, parentDocumentId, revision) =>",
    "to": "submitMediaExport: async (instanceId, port, parentDocumentId, revision, attachment) =>"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🚚️browser-frame-transport/🟦️.ts",
    "from": "send(instanceId, { operation: \"submit\" })",
    "to": "send(instanceId, attachment ? { operation: \"submit\", attachment } : { operation: \"submit\" })"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎬️wgpu-browser-media/🟦️.ts",
    "from": "  it(\"refuses candidate, retired, forged owner and foreign operation handles\", async () => {",
    "to": "  it(\"forwards a validated selected attachment through the accepted worker slot\", async () => {\n    const submitMediaExport = vi.fn(async () => handle);\n    const registry = new BrowserMediaRegistry(() => ({ ...port(), submitMediaExport }));\n    registry.accept([slot()]);\n    const attachment = { kind: \"attachment\" as const, id: \"港/📎\", canonicalRevision: Array.from({ length: 32 }, (_, i) => i) };\n    for (const invalid of [{ ...attachment, id: \"\" }, { ...attachment, id: \"x\".repeat(4097) }, { ...attachment, canonicalRevision: [256, ...attachment.canonicalRevision.slice(1)] }, { ...attachment, extra: true }]) {\n      await expect(registry.execute({ ...command(\"submit\"), attachment: invalid } as BrowserMediaCommand)).rejects.toThrow(\"browser-media.attachment\");\n    }\n    await registry.execute({ ...command(\"submit\"), attachment } as BrowserMediaCommand);\n    expect(submitMediaExport).toHaveBeenCalledWith(17, \"playback:out\", \"document-7\", handle.base_revision, attachment);\n    await registry.close();\n  });\n  it(\"refuses candidate, retired, forged owner and foreign operation handles\", async () => {"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎬️wgpu-browser-media/🟦️.ts",
    "from": "  for (const terminal of [\"close\", \"fault\", \"quarantine\"] as const)",
    "to": "  it(\"preserves selected identity through the frame message\", async () => {\n    const worker = new Worker(); const lane = transport(worker);\n    worker.reply({ kind: \"booted\", lifecycle: 1 }); frame(worker, [slot()]);\n    const attachment = { kind: \"attachment\" as const, id: \"港/📎\", canonicalRevision: Array.from({ length: 32 }, (_, i) => i) };\n    const pending = lane.mediaPort(slot().token).submitMediaExport(17, \"playback:out\", \"document-7\", handle.base_revision, attachment);\n    const request = worker.messages.at(-1)! as BrowserMediaCommand;\n    expect(request).toMatchObject({ operation: \"submit\", attachment });\n    worker.reply({ kind: \"media-result\", lifecycle: 1, requestId: request.requestId, slotToken: request.slotToken, result: handle });\n    await expect(pending).resolves.toEqual(handle);\n    lane.close();\n  });\n  for (const terminal of [\"close\", \"fault\", \"quarantine\"] as const)"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎬️media/🚚️lifecycle/🟦️.ts",
    "from": "async function receiveExport(operation: MediaExportOperation, receiver: MediaExportReceiverV1, generation?: bigint)",
    "to": "async function receiveExport(operation: MediaExportOperation, receiver: { readonly begin: (descriptor: readonly number[], status: MediaExportStatus) => Promise<void> | void; readonly page: MediaExportReceiverV1[\"page\"] }, generation?: bigint)"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎬️media/🚚️lifecycle/🟦️.ts",
    "from": "if (status.mime_type !== operation.mediaType) refusal = new Error(\"media-export.media-type\");",
    "to": "if (operation.attachment == null && status.mime_type !== operation.mediaType) refusal = new Error(\"media-export.media-type\");"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎬️media/🚚️lifecycle/🟦️.ts",
    "from": "await receiver.begin(status.descriptor);",
    "to": "await receiver.begin(status.descriptor, status);"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎬️media/🚚️lifecycle/🟦️.ts",
    "from": "/** 📤️ Collects a declared output under one saved document revision and the producer's exact returned handle. */",
    "to": "/** 📎️ Delivers a selected producer's authenticated descriptor and pages through the same bounded lifecycle. */\nexport async function receiveSelectedMediaExportBytes(operation: Omit<MediaExportOperation, \"mediaType\" | \"attachment\"> & { readonly attachment: MediaExportAttachment }, receiver: { readonly begin: (status: MediaExportStatus) => Promise<void> | void; readonly page: MediaExportReceiverV1[\"page\"] }): Promise<boolean> {\n  return await receiveExport({ ...operation, mediaType: \"\" }, { begin: (_, status) => receiver.begin(status), page: receiver.page }) !== null;\n}\n\n/** 📤️ Collects a declared output under one saved document revision and the producer's exact returned handle. */"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎬️media/📤️file/selected.ts",
    "create": "import type { AppDocumentIdentity, MediaExportAttachment, MediaExportStatus } from \"@semio-tech/framework/wire-contracts\";\nimport { receiveSelectedMediaExportBytes, type MediaTransportPort } from \"../🚚️lifecycle/🟦️.ts\";\nimport type { SegmentedDownloadSink, SegmentedDownloadSinkFactory } from \"../../🧱️elements/📤️SegmentedDownload/🟦️.ts\";\n\nexport type SelectedMediaDownload = {\n  readonly instanceId: number;\n  readonly parentDocumentId: string;\n  readonly outputPort: string;\n  readonly attachment: MediaExportAttachment;\n  readonly port: MediaTransportPort & { readonly readAppDocumentIdentity: (instanceId: number) => Promise<AppDocumentIdentity> };\n  readonly signal: AbortSignal;\n  readonly current: () => boolean;\n  readonly progress: (completed: number, total: number | null) => void;\n  readonly sinkFactory: SegmentedDownloadSinkFactory;\n  readonly yieldTurn?: () => Promise<void>;\n};\n\nfunction text(bytes: Uint8Array, cursor: { offset: number }): string {\n  let length = 0, shift = 0, count = 0, byte: number;\n  do {\n    if (cursor.offset >= bytes.length || count === 3) throw new Error(\"selected-media.descriptor-length\");\n    byte = bytes[cursor.offset++]!;\n    length += (byte & 127) * 2 ** shift;\n    shift += 7; count += 1;\n  } while (byte & 128);\n  if (length === 0 || length > 4096 || (count > 1 && byte === 0) || cursor.offset + length > bytes.length) throw new Error(\"selected-media.descriptor-length\");\n  const value = new TextDecoder(\"utf-8\", { fatal: true, ignoreBOM: true }).decode(bytes.subarray(cursor.offset, cursor.offset + length));\n  cursor.offset += length;\n  return value;\n}\n\n/** 🪪️ Checks the complete selected descriptor against the originally captured attachment revision. */\nexport function selectedMediaFilename(descriptor: readonly number[], attachment: MediaExportAttachment): string {\n  const descriptorLimit = 1 + (2 + 4096) * 2 + 32;\n  if (descriptor.length > descriptorLimit || descriptor.some(byte => !Number.isInteger(byte) || byte < 0 || byte > 255)) throw new Error(\"selected-media.descriptor\");\n  const bytes = Uint8Array.from(descriptor), cursor = { offset: 0 };\n  if (bytes[cursor.offset++] !== 1) throw new Error(\"selected-media.descriptor-version\");\n  const id = text(bytes, cursor);\n  if (id !== attachment.id || cursor.offset + 32 > bytes.length || attachment.canonicalRevision.length !== 32) throw new Error(\"selected-media.selector\");\n  for (const byte of attachment.canonicalRevision) if (bytes[cursor.offset++] !== byte) throw new Error(\"selected-media.selector\");\n  const filename = text(bytes, cursor);\n  if (cursor.offset !== bytes.length) throw new Error(\"selected-media.descriptor-trailing\");\n  let safe = filename.replace(/[\\x00-\\x1f\\x7f/\\\\:*?\"<>|]/gu, \"_\").replace(/[. ]+$/u, \"_\");\n  if (/^(con|prn|aux|nul|com[1-9]|lpt[1-9])(?:\\.|$)/iu.test(safe)) safe = \"_\" + safe;\n  if (new TextEncoder().encode(safe).length > 255) {\n    const dot = safe.lastIndexOf(\".\");\n    const suffix = dot > 0 && /^\\.[A-Za-z0-9]{1,16}$/u.test(safe.slice(dot)) ? safe.slice(dot) : \"\";\n    const stem = suffix ? safe.slice(0, dot) : safe;\n    const encoder = new TextEncoder(), budget = 255 - encoder.encode(suffix).length;\n    let prefix = \"\", used = 0;\n    for (const scalar of stem) {\n      const size = encoder.encode(scalar).length;\n      if (used + size > budget) break;\n      prefix += scalar; used += size;\n    }\n    safe = prefix.replace(/[. ]+$/u, \"\") + suffix;\n  }\n  return safe || \"attachment\";\n}\n\n/** 📥️ Delivers an immutable selected snapshot only for its captured owner and complete revision. */\nexport async function downloadSelectedMedia(operation: SelectedMediaDownload): Promise<boolean> {\n  const { instanceId, parentDocumentId, outputPort, port } = operation;\n  const source = operation.attachment;\n  const cancelled = () => operation.signal.aborted || !operation.current();\n  if (cancelled()) return false;\n  if (!outputPort || new TextEncoder().encode(outputPort).length > 4096) throw new Error(\"selected-media.port\");\n  if (source.kind !== \"attachment\" || source.canonicalRevision.length !== 32 || source.canonicalRevision.some(byte => !Number.isInteger(byte) || byte < 0 || byte > 255)) throw new Error(\"selected-media.selector\");\n  const attachment: MediaExportAttachment = { kind: \"attachment\", id: source.id, canonicalRevision: [...source.canonicalRevision] };\n  let revision = 0n;\n  for (const byte of attachment.canonicalRevision.slice(0, 8)) revision = (revision << 8n) | BigInt(byte);\n  const identity = await port.readAppDocumentIdentity(instanceId);\n  if (cancelled()) return false;\n  if (identity.app_instance_id !== instanceId || identity.parent_document_id !== parentDocumentId || identity.base_revision !== revision) throw new Error(\"selected-media.owner\");\n  const currentOwner = async (): Promise<boolean> => {\n    if (cancelled()) return false;\n    const latest = await port.readAppDocumentIdentity(instanceId);\n    if (cancelled()) return false;\n    if (latest.app_instance_id !== instanceId || latest.parent_document_id !== parentDocumentId) throw new Error(\"selected-media.owner\");\n    return true;\n  };\n  const delivery: { sink?: SegmentedDownloadSink } = {};\n  const abort = async (reason: unknown) => { const sink = delivery.sink; delete delivery.sink; await sink?.abort(reason); };\n  operation.progress(0, null);\n  try {\n    const exported = await receiveSelectedMediaExportBytes({\n      instanceId, parentDocumentId, revision, outputPort, attachment, port, cancelled,\n      progress: status => operation.progress(Number(status.applied_progress > BigInt(Number.MAX_SAFE_INTEGER) ? BigInt(Number.MAX_SAFE_INTEGER) : status.applied_progress), null),\n      ...(operation.yieldTurn === undefined ? {} : { yieldTurn: operation.yieldTurn }),\n    }, {\n      begin: async (status: MediaExportStatus) => {\n        const filename = selectedMediaFilename(status.descriptor, attachment);\n        if (!/^[a-z0-9!#$&^_.+-]+\\/[a-z0-9!#$&^_.+-]+$/u.test(status.mime_type)) throw new Error(\"selected-media.mime\");\n        if (!await currentOwner()) return;\n        delivery.sink = await operation.sinkFactory(filename, status.mime_type);\n      },\n      page: async (chunk, completed, total) => {\n        if (!delivery.sink) throw new Error(\"selected-media.sink-unavailable\");\n        await delivery.sink.write(chunk);\n        operation.progress(completed, total);\n      },\n    });\n    if (!exported || !await currentOwner()) { await abort(\"selected-media.cancelled\"); return false; }\n    if (!delivery.sink) throw new Error(\"selected-media.sink-unavailable\");\n    await delivery.sink.close();\n    return true;\n  } catch (error) { await abort(error); throw error; }\n}\n"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎬️media/📤️file/selected.test.ts",
    "create": "import { describe, expect, it, vi } from \"vitest\";\nimport { downloadSelectedMedia, selectedMediaFilename } from \"./selected.ts\";\n\nconst canonicalRevision = [0, 0, 0, 0, 0, 0, 0, 9, ...Array.from({ length: 24 }, (_, i) => 128 + i)];\nconst attachment = { kind: \"attachment\" as const, id: \"港/📎\", canonicalRevision };\nconst handle = { app_instance_id: 17, parent_document_id: \"doc\", base_revision: 9n, operation_id: 1n, generation: 4n };\nfunction descriptor(id = attachment.id, revision = canonicalRevision, filename = \"résumé-港.pdf\"): number[] {\n  const encode = (value: string) => {\n    const bytes = [...new TextEncoder().encode(value)];\n    const length: number[] = [];\n    let remaining = bytes.length;\n    do {\n      const fragment = remaining & 127;\n      remaining >>>= 7;\n      length.push(fragment | (remaining ? 128 : 0));\n    } while (remaining);\n    return [...length, ...bytes];\n  };\n  return [1, ...encode(id), ...revision, ...encode(filename)];\n}\nfunction setup(bytes: number[] = [1, 2]) {\n  const sink = { write: vi.fn(async (_: Uint8Array) => {}), close: vi.fn(async () => {}), abort: vi.fn(async (_: unknown) => {}) };\n  const status = { handle, state: \"complete\" as const, applied_progress: 1n, checkpoint_available: false, mime_type: \"application/pdf\", total_bytes: BigInt(bytes.length), detail: \"\", descriptor: descriptor() };\n  const port = { readAppDocumentIdentity: vi.fn(async () => ({ app_instance_id: 17, parent_document_id: \"doc\", base_revision: 9n })), submitMediaExport: vi.fn(async () => handle), pollMediaExport: vi.fn(async () => status), cancelMediaExport: vi.fn(async () => {}), takeMediaExportChunk: vi.fn(async () => ({ handle, data: Uint8Array.from(bytes), terminal: true })) };\n  const sinkFactory = vi.fn(async (_: string, __: string) => sink);\n  const abort = new AbortController();\n  const operation = { instanceId: 17, parentDocumentId: \"doc\", outputPort: \"pdf.attachment\", attachment, port, signal: abort.signal, current: () => true, progress: vi.fn(), sinkFactory, yieldTurn: async () => {} };\n  return { sink, status, port, sinkFactory, abort, operation };\n}\n\ndescribe(\"selected attachment delivery\", () => {\n  it(\"retains Unicode names and sanitizes unsafe paths\", () => {\n    expect(selectedMediaFilename(descriptor(), attachment)).toBe(\"résumé-港.pdf\");\n    expect(selectedMediaFilename(descriptor(attachment.id, canonicalRevision, \"港\".repeat(100) + \".pdf\"), attachment)).toBe(\"港\".repeat(83) + \".pdf\");\n    expect(selectedMediaFilename(descriptor(attachment.id, canonicalRevision, \"📎\".repeat(100) + \".jpeg\"), attachment)).toBe(\"📎\".repeat(62) + \".jpeg\");\n    expect(selectedMediaFilename(descriptor(attachment.id, canonicalRevision, \"../CON\"), attachment)).toBe(\".._CON\");\n    expect(selectedMediaFilename(descriptor(attachment.id, canonicalRevision, \"CON.txt\"), attachment)).toBe(\"_CON.txt\");\n    const tail = [...canonicalRevision]; tail[31] = tail[31]! ^ 1;\n    for (const malformed of [[], [2], [...descriptor(), 0], descriptor(\"other\"), descriptor(attachment.id, tail), [1, 1, 255, ...canonicalRevision, 1, 97], [1, 128, 0], descriptor().slice(0, -1)]) expect(() => selectedMediaFilename(malformed, attachment)).toThrow();\n  });\n  it(\"bounds the descriptor before reading any field\", () => {\n    const exact = { ...attachment, id: \"a\".repeat(4096) };\n    const maximum = descriptor(exact.id, canonicalRevision, \"b\".repeat(4096));\n    expect(maximum).toHaveLength(8229);\n    expect(selectedMediaFilename(maximum, exact)).toHaveLength(255);\n    const invalid = new Array<number>(8230);\n    Object.defineProperty(invalid, 0, { get() { throw Error(\"descriptor was scanned\"); } });\n    expect(() => selectedMediaFilename(invalid, exact)).toThrow(\"selected-media.descriptor\");\n  });\n  it(\"verifies selected authority before opening a sink and delivers exact bytes\", async () => {\n    const t = setup();\n    await expect(downloadSelectedMedia(t.operation)).resolves.toBe(true);\n    expect(t.port.submitMediaExport).toHaveBeenCalledWith(17, \"pdf.attachment\", \"doc\", 9n, attachment);\n    expect(t.sinkFactory).toHaveBeenCalledWith(\"résumé-港.pdf\", \"application/pdf\");\n    expect(t.sink.write).toHaveBeenCalledWith(Uint8Array.from([1, 2]));\n    expect(t.sink.close).toHaveBeenCalledOnce();\n  });\n  it(\"closes a valid zero-byte snapshot\", async () => {\n    const t = setup([]);\n    await expect(downloadSelectedMedia(t.operation)).resolves.toBe(true);\n    expect(t.sink.write).not.toHaveBeenCalled();\n    expect(t.sink.close).toHaveBeenCalledOnce();\n  });\n  it(\"rejects wrong full revision and invalid MIME before sink creation\", async () => {\n    for (const kind of [\"revision\", \"mime\"]) {\n      const t = setup();\n      if (kind === \"revision\") t.status.descriptor[attachment.id.length + 10] = t.status.descriptor[attachment.id.length + 10]! ^ 1;\n      else t.status.mime_type = \"bad mime\";\n      await expect(downloadSelectedMedia(t.operation)).rejects.toThrow();\n      expect(t.sinkFactory).not.toHaveBeenCalled();\n      expect(t.sink.close).not.toHaveBeenCalled();\n    }\n  });\n  it(\"aborts a sink on a mismatched drained total\", async () => {\n    const t = setup(); t.status.total_bytes = 3n;\n    await expect(downloadSelectedMedia(t.operation)).rejects.toThrow(\"media-export.length\");\n    expect(t.sink.abort).toHaveBeenCalledOnce();\n    expect(t.sink.close).not.toHaveBeenCalled();\n  });\n  it(\"cancels the sealed selected output without draining after owner cancellation\", async () => {\n    const t = setup();\n    t.port.pollMediaExport.mockImplementation(async () => { t.abort.abort(); return t.status; });\n    await expect(downloadSelectedMedia(t.operation)).resolves.toBe(false);\n    expect(t.port.cancelMediaExport).toHaveBeenCalledOnce();\n    expect(t.port.takeMediaExportChunk).not.toHaveBeenCalled();\n    expect(t.sinkFactory).not.toHaveBeenCalled();\n  });\n  it(\"does not start for a retired owner or a different original document\", async () => {\n    const t = setup(); t.abort.abort();\n    await expect(downloadSelectedMedia(t.operation)).resolves.toBe(false);\n    expect(t.port.submitMediaExport).not.toHaveBeenCalled();\n    const u = setup();\n    await expect(downloadSelectedMedia({ ...u.operation, parentDocumentId: \"other\" })).rejects.toThrow(\"selected-media.owner\");\n    expect(u.port.submitMediaExport).not.toHaveBeenCalled();\n  });\n});\n"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧷️handle-contract/🟦️.ts",
    "from": "import type { MediaExportHandle, MediaExportStatus }",
    "to": "import type { MediaExportAttachment, MediaExportHandle, MediaExportStatus }"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧷️handle-contract/🟦️.ts",
    "from": "parentDocumentId: string, revision: bigint) => Promise<MediaExportHandle>",
    "to": "parentDocumentId: string, revision: bigint, attachment?: MediaExportAttachment | null) => Promise<MediaExportHandle>"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧩️shell-core-state/🟦️.ts",
    "from": "export type ShellEffectOwnerForward = {",
    "to": "import type { SelectedMediaDownload } from \"../../../🎬️media/📤️file/selected.ts\";\n\nexport type ShellEffectOwnerForward = {"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧩️shell-core-state/🟦️.ts",
    "from": "    readonly current: () => boolean;\n    readonly refresh:",
    "to": "    readonly current: () => boolean;\n    readonly selectedMediaPort?: SelectedMediaDownload[\"port\"];\n    readonly refresh:"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📤️export-effects/🟦️.ts",
    "from": "import { runIconExportBatch }",
    "to": "import { downloadSelectedMedia } from \"../../../../🎬️media/📤️file/selected.ts\";\nimport { runIconExportBatch }"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📤️export-effects/🟦️.ts",
    "from": "/** 🎞️ Runs a video render export and announces its outcome. */",
    "to": "/** 📎️ Runs a selected download only against the actor that issued the effect. */\nexport async function applySelectedMediaExportEffect({ segmentedDownloadAbortRef, documentTransferRef, isCurrentEffectOwner, effect, baseSession, effectOwner }: Pick<ShellCoreAfterSpawnedSession, \"segmentedDownloadAbortRef\" | \"documentTransferRef\" | \"isCurrentEffectOwner\"> & { readonly effect: Extract<Effect, Readonly<Record<\"downloadSelectedMediaExport\", unknown>>>; readonly baseSession: ActiveSession; readonly effectOwner: ShellEffectOwnerForward }): Promise<void> {\n  const { port: outputPort, parentDocumentId, selector } = effect.downloadSelectedMediaExport;\n  if (!outputPort || new TextEncoder().encode(outputPort).length > 4096) throw new Error(\"selected-media.port\");\n  const port = effectOwner.browserActor ? effectOwner.browserActor.selectedMediaPort : effectOwner.plugin;\n  if (!port) throw new Error(\"selected-media.actor-port-missing\");\n  if (!isCurrentEffectOwner(effectOwner)) throw new Error(\"selected-media.owner-retired\");\n  const task = documentTransferRef.current.trackDocumentTransfer(selector.id.slice(0, 128), baseSession.pluginId, \"export\");\n  try {\n    const delivered = await downloadSelectedMedia({ instanceId: baseSession.instanceId, parentDocumentId, outputPort, attachment: selector, port, signal: AbortSignal.any([segmentedDownloadAbortRef.current.signal, task.signal]), current: () => isCurrentEffectOwner(effectOwner), progress: (completed, total) => task.progress(completed, total), sinkFactory: shellSegmentedDownloadSinkFactory });\n    if (!delivered) throw new DOMException(\"Download cancelled\", \"AbortError\");\n  } finally { task.finish(); }\n}\n\n/** 🎞️ Runs a video render export and announces its outcome. */"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/🟦️.ts",
    "from": "import { applyDownloadMediaExportEffect, applyIconRenderExportEffect, applyVideoRenderExportEffect }",
    "to": "import { applyDownloadMediaExportEffect, applySelectedMediaExportEffect, applyIconRenderExportEffect, applyVideoRenderExportEffect }"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/🟦️.ts",
    "from": "\"downloadMediaExport\" in effect || \"replayShellCommand\"",
    "to": "\"downloadMediaExport\" in effect || \"downloadSelectedMediaExport\" in effect || \"replayShellCommand\""
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/🟦️.ts",
    "from": "        if (\"downloadMediaExport\" in effect) {",
    "to": "        if (\"downloadSelectedMediaExport\" in effect) {\n          const name = effect.downloadSelectedMediaExport.selector.id.slice(0, 128);\n          try {\n            await applySelectedMediaExportEffect({ segmentedDownloadAbortRef, documentTransferRef: core.documentTransferRef, isCurrentEffectOwner, effect, baseSession, effectOwner });\n          } catch (error) {\n            const status = hostOutputFailureStatusV1(error, segmentedDownloadAbortRef.current.signal);\n            announce({ kind: \"download\", status, name });\n            if (status === \"cancelled\") continue;\n            throw error;\n          }\n          announce({ kind: \"download\", status: \"done\", name });\n          continue;\n        }\n        if (\"downloadMediaExport\" in effect) {"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📤️export-effects/🧪️tests/🟦️.test.ts",
    "from": "import { applyDownloadMediaExportEffect }",
    "to": "import { applyDownloadMediaExportEffect, applySelectedMediaExportEffect }"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📤️export-effects/🧪️tests/🟦️.test.ts",
    "append": "\ntest(\"selected effect uses its captured actor port and never falls back to another plugin\", async () => {\n  const revision = [0, 0, 0, 0, 0, 0, 0, 9, ...Array(24).fill(0)];\n  const handle = { app_instance_id: 17, parent_document_id: \"doc\", base_revision: 9n, operation_id: 1n, generation: 1n };\n  const calls: string[] = []; let finished = 0;\n  const actorPort = { readAppDocumentIdentity: async () => ({ app_instance_id: 17, parent_document_id: \"doc\", base_revision: 9n }), submitMediaExport: async () => { calls.push(\"actor\"); return handle; }, pollMediaExport: async () => ({ handle, state: \"complete\", applied_progress: 0n, checkpoint_available: false, mime_type: \"application/pdf\", total_bytes: 0n, detail: \"\", descriptor: [2] }), takeMediaExportChunk: async () => ({ handle, data: new Uint8Array(), terminal: true }), cancelMediaExport: async () => {} };\n  const args = { segmentedDownloadAbortRef: { current: new AbortController() }, documentTransferRef: { current: { trackDocumentTransfer: () => ({ signal: new AbortController().signal, progress() {}, finish() { finished += 1; } }) } }, isCurrentEffectOwner: () => true, effect: { downloadSelectedMediaExport: { port: \"pdf.attachment\", parentDocumentId: \"doc\", selector: { kind: \"attachment\", id: \"file\", canonicalRevision: revision } } }, baseSession: { pluginId: \"pdf\", instanceId: 17 }, effectOwner: { plugin: { submitMediaExport: () => { calls.push(\"wrong-plugin\"); } }, browserActor: { selectedMediaPort: actorPort } } } as unknown as Parameters<typeof applySelectedMediaExportEffect>[0];\n  await expect(applySelectedMediaExportEffect(args)).rejects.toThrow(\"selected-media.descriptor-version\");\n  expect(calls).toEqual([\"actor\"]);\n  expect(finished).toBe(1);\n  delete (args.effectOwner.browserActor as { selectedMediaPort?: unknown }).selectedMediaPort;\n  await expect(applySelectedMediaExportEffect(args)).rejects.toThrow(\"selected-media.actor-port-missing\");\n  expect(calls).toEqual([\"actor\"]);\n});\n"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎬️media/🚚️lifecycle/🟦️.ts",
    "from": "    const maximumPages = SEGMENTED_DOWNLOAD_CONTRACT.maximumOutstandingChunks;\n    for (let page = 1; page <= maximumPages + 1; page += 1) {\n      checkpoint();",
    "to": "    const maximumPages = SEGMENTED_DOWNLOAD_CONTRACT.maximumOutstandingChunks;\n    for (let page = 1; page <= maximumPages + 1; page += 1) {\n      if (operation.attachment && operation.cancelled()) { await cancelRunning(operation, handle); return null; }\n      checkpoint();"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎬️media/🚚️lifecycle/🟦️.ts",
    "from": "      deliveryPages = page;\n      if (!sameHandle(chunk.handle, handle))",
    "to": "      deliveryPages = page;\n      if (operation.attachment && operation.cancelled() && !chunk.terminal) { await cancelRunning(operation, handle); return null; }\n      if (!sameHandle(chunk.handle, handle))"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎬️media/🚚️lifecycle/🟦️.ts",
    "from": "  let latest = started;\n  let phase =",
    "to": "  let latest = started;\n  let selectedProgressAt = started;\n  let phase ="
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎬️media/🚚️lifecycle/🟦️.ts",
    "from": "    if (current - started >= MEDIA_EXPORT_OPERATION_POLICY.maximumDurationMs) {",
    "to": "    if (current - (operation.attachment ? selectedProgressAt : started) >= MEDIA_EXPORT_OPERATION_POLICY.maximumDurationMs) {"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎬️media/🚚️lifecycle/🟦️.ts",
    "from": "      if (advanced) movedAt = pollFinished;\n      progress = status.applied_progress;",
    "to": "      if (advanced) movedAt = pollFinished;\n      if (operation.attachment && status.applied_progress > progress) selectedProgressAt = latest;\n      progress = status.applied_progress;"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎬️media/🚚️lifecycle/🟦️.ts",
    "from": "  phase = \"delivery\";\n  sample(now(), \"delivery-start\");",
    "to": "  phase = \"delivery\";\n  if (operation.attachment) selectedProgressAt = latest;\n  sample(now(), \"delivery-start\");"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎬️media/🚚️lifecycle/🟦️.ts",
    "from": "        try { await receiver.page(chunk.data, Number(bytes), total); }\n        catch (reason) { deliveryRefusal = { reason }; }",
    "to": "        try { await receiver.page(chunk.data, Number(bytes), total); }\n        catch (reason) { deliveryRefusal = { reason }; }\n        if (operation.attachment && deliveryRefusal === undefined) { checkpoint(); selectedProgressAt = latest; }"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎬️media/🚚️lifecycle/selected-deadline.test.ts",
    "create": "import { describe, expect, it, vi } from \"vitest\";\nimport { receiveMediaExportBytes, receiveSelectedMediaExportBytes, type MediaTransportPort } from \"./🟦️.ts\";\n\nconst attachment = { kind: \"attachment\" as const, id: \"港\", canonicalRevision: Array(32).fill(0) };\nconst handle = { app_instance_id: 1, parent_document_id: \"doc\", base_revision: 0n, operation_id: 1n, generation: 1n };\n\ndescribe(\"selected export progress deadline\", () => {\n  it(\"allows progress beyond the ordinary absolute deadline\", async () => {\n    let clock = 0, polls = 0, pages = 0;\n    const port: MediaTransportPort = {\n      submitMediaExport: async () => handle,\n      pollMediaExport: async () => { clock += 200_000; polls++; return { handle, state: polls < 4 ? \"running\" : \"complete\", applied_progress: BigInt(polls), checkpoint_available: false, mime_type: \"application/octet-stream\", total_bytes: 2n, detail: \"\", descriptor: [1] }; },\n      takeMediaExportChunk: async () => { clock += 200_000; pages++; return { handle, data: Uint8Array.of(pages), terminal: pages === 2 }; },\n      cancelMediaExport: async () => {},\n    };\n    const operation = { instanceId: 1, parentDocumentId: \"doc\", revision: 0n, outputPort: \"file\", attachment, port, cancelled: () => false, progress: () => {}, yieldTurn: async () => {}, now: () => clock };\n    expect(await receiveSelectedMediaExportBytes(operation, { begin: () => {}, page: () => {} })).toBe(true);\n    expect(clock).toBeGreaterThan(300_000);\n    clock = 0; polls = 0; pages = 0;\n    await expect(receiveMediaExportBytes({ ...operation, attachment: null, mediaType: \"application/octet-stream\" }, { begin: () => {}, page: () => {} })).rejects.toThrow(\"media-export.deadline\");\n  });\n  it(\"times out and cancels without progress while polling or reading a page\", async () => {\n    for (const phase of [\"poll\", \"read\", \"write\"] as const) {\n      let clock = 0;\n      const cancel = vi.fn(async () => {});\n      const port: MediaTransportPort = {\n        submitMediaExport: async () => handle,\n        pollMediaExport: async () => { if (phase === \"poll\") clock += 300_000; return { handle, state: phase === \"poll\" ? \"running\" : \"complete\", applied_progress: 0n, checkpoint_available: false, mime_type: \"application/octet-stream\", total_bytes: 1n, detail: \"\", descriptor: [1] }; },\n        takeMediaExportChunk: async () => { if (phase === \"read\") clock += 300_000; return { handle, data: Uint8Array.of(1), terminal: false }; },\n        cancelMediaExport: cancel,\n      };\n      const operation = { instanceId: 1, parentDocumentId: \"doc\", revision: 0n, outputPort: \"file\", attachment, port, cancelled: () => false, progress: () => {}, yieldTurn: async () => {}, now: () => clock };\n      await expect(receiveSelectedMediaExportBytes(operation, { begin: () => {}, page: () => { if (phase === \"write\") clock += 300_000; } })).rejects.toThrow(\"media-export.deadline\");\n      expect(cancel).toHaveBeenCalledOnce();\n    }\n  });\n});\n\nit(\"cancels a rejected selected output without draining and reports failed cleanup\", async () => {\n  for (const phase of [\"descriptor\", \"capacity\", \"write\", \"cleanup\"] as const) {\n    const cancel = vi.fn(async () => { if (phase === \"cleanup\") throw Error(\"cancel refused\"); });\n    const take = vi.fn(async () => ({ handle, data: Uint8Array.of(1), terminal: false }));\n    const port: MediaTransportPort = {\n      submitMediaExport: async () => handle,\n      pollMediaExport: async () => ({ handle, state: \"complete\", applied_progress: 0n, checkpoint_available: false, mime_type: \"application/octet-stream\", total_bytes: phase === \"capacity\" ? 134_217_729n : 2n, detail: \"\", descriptor: [1] }),\n      takeMediaExportChunk: take, cancelMediaExport: cancel,\n    };\n    const operation = { instanceId: 1, parentDocumentId: \"doc\", revision: 0n, outputPort: \"file\", attachment, port, cancelled: () => false, progress: () => {}, yieldTurn: async () => {}, now: () => 0 };\n    const delivery = { begin: () => { if (phase === \"descriptor\" || phase === \"cleanup\") throw Error(\"bad descriptor\"); }, page: () => { if (phase === \"write\") throw Error(\"sink failed\"); } };\n    await expect(receiveSelectedMediaExportBytes(operation, delivery)).rejects.toThrow(phase === \"cleanup\" ? \"selected-media.cleanup-unconfirmed\" : phase === \"capacity\" ? \"media-export.capacity\" : phase === \"write\" ? \"sink failed\" : \"bad descriptor\");\n    expect(cancel).toHaveBeenCalledOnce();\n    expect(take).toHaveBeenCalledTimes(phase === \"write\" ? 1 : 0);\n  }\n});\n"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎬️media/🚚️lifecycle/🟦️.ts",
    "from": "    const maximumPages = SEGMENTED_DOWNLOAD_CONTRACT.maximumOutstandingChunks;",
    "to": "    if (operation.attachment && refusal) throw refusal;\n    if (operation.attachment && deliveryRefusal !== undefined) throw deliveryRefusal.reason;\n    const maximumPages = SEGMENTED_DOWNLOAD_CONTRACT.maximumOutstandingChunks;"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎬️media/🚚️lifecycle/🟦️.ts",
    "from": "      if (chunk.data.byteLength === 0) refusal ??= new Error(\"media-export.empty-page\");\n      const current = now();",
    "to": "      if (chunk.data.byteLength === 0) refusal ??= new Error(\"media-export.empty-page\");\n      if (operation.attachment && refusal) throw refusal;\n      if (operation.attachment && deliveryRefusal !== undefined) throw deliveryRefusal.reason;\n      const current = now();"
  },
  {
    "file": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎬️media/🚚️lifecycle/🟦️.ts",
    "from": "    if (!drained) await cancelRunning(operation, handle).catch(() => {});\n    throw error;",
    "to": "    if (!drained) {\n      try { await cancelRunning(operation, handle); }\n      catch (cleanup) { if (operation.attachment) throw new AggregateError([error, cleanup], \"selected-media.cleanup-unconfirmed\"); }\n    }\n    throw error;"
  }
];
const outputs = new Map();
for (const c of changes) {
 if (c.create !== undefined) { try { await access(c.file); throw Error('new file already exists: ' + c.file); } catch (error) { if (error.code !== 'ENOENT') throw error; } }
 let s = c.create !== undefined ? c.create : outputs.get(c.file) ?? await readFile(c.file, 'utf8');
 if (c.append !== undefined) s += c.append;
 else if (c.from !== undefined) { const first = s.indexOf(c.from); if (first < 0 || s.indexOf(c.from, first + c.from.length) >= 0) throw Error('anchor missing or ambiguous: ' + c.file + ' ' + c.from); s = s.slice(0, first) + c.to + s.slice(first + c.from.length); }
 outputs.set(c.file, s);
}
if (process.argv.includes('--apply') && !process.argv.includes('--check')) for (const [file, text] of outputs) await writeFile(file, text);
console.log('Validated ' + changes.length + ' anchors in ' + outputs.size + ' files');
