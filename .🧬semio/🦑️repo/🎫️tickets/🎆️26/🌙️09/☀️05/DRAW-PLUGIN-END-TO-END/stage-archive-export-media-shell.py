from pathlib import Path
import difflib,re

ticket=Path(__file__).parent.resolve()
framework=Path("🧰️framework")
os_modules=framework/"🛍️products/💻️os/🔨️modules"
modules=framework/"🔨️modules"
renderer=os_modules/"📺️renderer/🧑‍🎨engine"
elements=renderer/"🧱️elements"
transfer=elements/"🏛️ShellHost/📤️document-transfer-tabs"
worker=os_modules/"🏪️store/👷️worker"
channel=modules/"🧾️app-channel"
scope={"Path":Path,"re":re,"staged":{}}
helper=(ticket/"check-staged-draw-graph.py").read_text()
exec(helper[helper.index("def changed_files(patch):"):helper.index("for patch in patches:")],scope)
base=scope["staged"]
changes={}

def edit(path, old, new):
    disk=base[path.resolve()] if path.resolve() in base else path.read_text()
    original,text=changes.get(path,(disk,disk))
    if text.count(old)!=1:
        raise ValueError(f"{path}: missing or duplicate anchor {old[:120]}")
    changes[path]=(original,text.replace(old,new,1))

p=modules/"🪢️wire-contracts/🟦️.ts"
anchor="export type DocumentArchiveLoadState ="
edit(p,anchor,'''export type DocumentArchiveReadback = { readonly archive: DocumentArchivePack; readonly blob_roster: ArchiveBytes };
export const DOCUMENT_ARCHIVE_BLOB_ROSTER_MAXIMUM_BYTES = 6 + 38 * 1024;
export const DOCUMENT_ARCHIVE_BLOB_ROSTER_PORT = "semio.document-archive.blob-roster";

/** 🧾️ Reads the bounded media receipt paired with one exact archive request. */
export function archiveBlobRosterReceipt(frame: AppFrameValue, sequence: number): Uint8Array | undefined {
  if (!("Media" in frame) || frame.Media.port !== DOCUMENT_ARCHIVE_BLOB_ROSTER_PORT || frame.Media.in_reply_to !== sequence) return undefined;
  const { data, descriptor } = frame.Media;
  if (descriptor.length !== 0 || data.length > DOCUMENT_ARCHIVE_BLOB_ROSTER_MAXIMUM_BYTES) throw new Error("archive.blob-roster.receipt");
  return Uint8Array.from(data);
}

'''+anchor)
p=framework/"📦️packages/🟦️typescript/🪢️wire-contracts/🟦️.ts"
edit(p,"DocumentArchiveOwnerRef, DocumentArchivePack,","DocumentArchiveOwnerRef, DocumentArchivePack, DocumentArchiveReadback,")
changes[p] = (changes[p][0], changes[p][1] + '\nexport { archiveBlobRosterReceipt, DOCUMENT_ARCHIVE_BLOB_ROSTER_MAXIMUM_BYTES } from "../../../🔨️modules/🪢️wire-contracts/🟦️.ts";\n')
p=channel/"🧳️archive-transfer/🟦️.ts"
edit(p,"AppFrameValue, DocumentArchiveLoadStatus, DocumentArchivePack","AppFrameValue, DocumentArchiveLoadStatus, DocumentArchivePack, DocumentArchiveReadback")
edit(p,'import { decodePackValue }', 'import { archiveBlobRosterReceipt } from "../../🪢️wire-contracts/🟦️.ts";\nimport { decodePackValue }')
edit(p,"  async read(): Promise<DocumentArchivePack> {\n    const seq",
    """  async read(): Promise<DocumentArchivePack> { return (await this.readArchive(false)).archive; }

  /** 📦️ Reads a canonical archive and the root roster of that exact reply. */
  readback(): Promise<DocumentArchiveReadback> { return this.readArchive(true); }

  private async readArchive(requireRoster: boolean): Promise<DocumentArchiveReadback> {
    const seq""")
edit(p,"    const archive = response.DocumentArchive.archive;", """    let blobRoster: Uint8Array | undefined;
    if (requireRoster) {
      for (const frame of frames) {
        const receipt = archiveBlobRosterReceipt(frame, seq);
        if (receipt === undefined) continue;
        if (blobRoster !== undefined) throw new Error("archive.blob-roster.duplicate-receipt");
        blobRoster = receipt;
      }
      if (blobRoster === undefined) throw new Error("archive.blob-roster.missing-receipt");
    }
    const archive = response.DocumentArchive.archive;""")
edit(p,"    return {\n      parent_pack,\n      parent_spr,\n      members: archive.members.map((entry) => ({\n        ordinal: entry.ordinal,\n        reference: { ...entry.reference },\n        owner: { parent: { ...entry.owner.parent }, slot: entry.owner.slot, child_id: entry.owner.child_id },\n        envelope_pack: Uint8Array.from(entry.envelope_pack),\n      })),\n    };",
    """    return {
      blob_roster: blobRoster ?? new Uint8Array(),
      archive: {
        parent_pack,
        parent_spr,
        members: archive.members.map((entry) => ({
          ordinal: entry.ordinal,
          reference: { ...entry.reference },
          owner: { parent: { ...entry.owner.parent }, slot: entry.owner.slot, child_id: entry.owner.child_id },
          envelope_pack: Uint8Array.from(entry.envelope_pack),
        })),
      },
    };""")
p=channel/"🟦️.ts"
edit(p,"  readDocumentArchive(): Promise<DocumentArchivePack> {","  readDocumentArchiveReadback() { return this.archives.readback(); }\n\n  readDocumentArchive(): Promise<DocumentArchivePack> {")
p=elements/"🔌️PluginRuntime/🧷️handle-contract/🟦️.ts"
edit(p,"  type DocumentArchivePack,\n","  type DocumentArchivePack,\n  type DocumentArchiveReadback,\n")
edit(p,"  readonly readAppDocumentArchive?: (instanceId: number) => Promise<DocumentArchivePack>;",
    "  readonly readAppDocumentArchive?: (instanceId: number) => Promise<DocumentArchivePack>;\n"
    "  readonly readAppDocumentArchiveReadback?: (instanceId: number) => Promise<DocumentArchiveReadback>;")
p=elements/"🔌️PluginRuntime/🔗️channel-adapter/🟦️.ts"
edit(p,"    readAppDocumentArchive: (instanceId) => requireChannel(instanceId).readDocumentArchive(),",
    "    readAppDocumentArchive: (instanceId) => requireChannel(instanceId).readDocumentArchive(),\n"
    "    readAppDocumentArchiveReadback: (instanceId) => requireChannel(instanceId).readDocumentArchiveReadback(),")
p=worker/"🧷️actor-reservation/📖️snapshot-read/🎭️actor/🟦️.ts"
edit(p,"AppFrameValue, DocumentArchivePack,","AppFrameValue, DocumentArchiveReadback,")
edit(p,"readArchive(current: () => boolean): Promise<DocumentArchivePack>","readArchive(current: () => boolean): Promise<DocumentArchiveReadback>")
edit(p, "import { encodeAppCommand }", 'import { archiveBlobRosterReceipt } from "@semio-tech/framework/wire-contracts";\nimport { encodeAppCommand }')
edit(p, "private command(make: (seq: bigint) => AppCommandValue): Promise<AppFrameValue>", "private command(make: (seq: bigint) => AppCommandValue, receiveAdjacent?: (frame: AppFrameValue, sequence: number) => boolean): Promise<AppFrameValue>")
edit(p, "    const body = \"DocumentArchive\" in frame", "    if (receiveAdjacent?.(frame, Number(sequence))) return true;\n    const body = \"DocumentArchive\" in frame")
edit(p, "  const reply = await this.command(seq => ({ReadDocumentArchive: {seq: Number(seq)}}));", '''  let blobRoster: Uint8Array | undefined;
  const reply = await this.command(seq => ({ReadDocumentArchive: {seq: Number(seq)}}), (frame, sequence) => {
   const receipt = archiveBlobRosterReceipt(frame, sequence);
   if (receipt === undefined) return false;
   if (blobRoster !== undefined) throw Error("archive.blob-roster.duplicate-receipt");
   blobRoster = receipt;
   return true;
  });''')
edit(p, "  return reply.DocumentArchive.archive;", '''  if (blobRoster === undefined) throw Error("archive.blob-roster.missing-receipt");
  return { archive: reply.DocumentArchive.archive, blob_roster: blobRoster };''')

p=modules/"🛰️backbone/📨️worker-messages/🟦️.ts"
edit(p,'readonly kind: "document-archive-page"; readonly requestId: string; readonly clientInstanceId: string; readonly scope: DocumentScope; readonly offset: number; readonly total: number; readonly bytes: Uint8Array }',
    'readonly kind: "document-archive-page"; readonly requestId: string; readonly clientInstanceId: string; readonly scope: DocumentScope; readonly offset: number; readonly total: number; readonly bytes: Uint8Array; readonly blobRoster?: Uint8Array }')
p=modules/"🛰️backbone/🧱️worker-wire/🟦️.ts"
edit(p,'import { DOCUMENT_ARCHIVE_MAXIMUM_BYTES }','import { DOCUMENT_ARCHIVE_BLOB_ROSTER_MAXIMUM_BYTES, DOCUMENT_ARCHIVE_MAXIMUM_BYTES }')
edit(p,'''      : response.kind === "document-archive-page" ? { ...response, bytes: base64StandardEncodeControlled(response.bytes, {
        maximumOutputBytes: Math.ceil(DOCUMENT_ARCHIVE_WORKER_PAGE_BYTES_V1 / 3) * 4,
        progress: () => true,
      }) } : response;''',
    '''      : response.kind === "document-archive-page" ? { ...response, bytes: base64StandardEncodeControlled(response.bytes, {
        maximumOutputBytes: Math.ceil(DOCUMENT_ARCHIVE_WORKER_PAGE_BYTES_V1 / 3) * 4,
        progress: () => true,
      }), ...(response.blobRoster === undefined ? {} : { blobRoster: base64StandardEncodeControlled(response.blobRoster, {
        maximumOutputBytes: Math.ceil(DOCUMENT_ARCHIVE_BLOB_ROSTER_MAXIMUM_BYTES / 3) * 4,
        progress: () => true,
      }) }) } : response;''')
edit(p,'''    const owner = workerDocumentTransferOwner(parsed, "bytes,clientInstanceId,kind,offset,requestId,scope,total");
    const { offset, total, bytes } = parsed;''',
    '''    const rosterPresent = Object.hasOwn(parsed, "blobRoster");
    const owner = workerDocumentTransferOwner(parsed, rosterPresent ? "blobRoster,bytes,clientInstanceId,kind,offset,requestId,scope,total" : "bytes,clientInstanceId,kind,offset,requestId,scope,total");
    const { offset, total, bytes } = parsed;''')
edit(p,'''    return { kind: parsed.kind, ...owner, offset, total, bytes: decoded };''',
    '''    if (!rosterPresent) return { kind: parsed.kind, ...owner, offset, total, bytes: decoded };
    const roster = parsed.blobRoster;
    if (offset !== 0 || total === 0 || typeof roster !== "string" ||
      roster.length > Math.ceil(DOCUMENT_ARCHIVE_BLOB_ROSTER_MAXIMUM_BYTES / 3) * 4) {
      throw new Error("backbone worker: invalid archive blob roster extent");
    }
    const blobRoster = base64StandardDecodeControlled(roster, { maximumOutputBytes: DOCUMENT_ARCHIVE_BLOB_ROSTER_MAXIMUM_BYTES, progress: () => true });
    return { kind: parsed.kind, ...owner, offset, total, bytes: decoded, blobRoster };''')
p=worker/"📤️document-archive/🟦️.ts"
edit(p,'const page = (offset: number, total: number, bytes: Uint8Array): void => post({ kind: "document-archive-page", requestId, scope, clientInstanceId, offset, total, bytes });',
    'const page = (offset: number, total: number, bytes: Uint8Array, blobRoster?: Uint8Array): void => post({ kind: "document-archive-page", requestId, scope, clientInstanceId, offset, total, bytes, ...(blobRoster === undefined ? {} : { blobRoster }) });')
edit(p,"    const archive = encodeDocumentArchiveBytes(await actor.readDocumentArchive(current));",
    "    const readback=await actor.readDocumentArchive(current);\n    const archive=encodeDocumentArchiveBytes(readback.archive);\n    const roster=Uint8Array.from(readback.blob_roster);")
edit(p,"      page(offset, archive.byteLength, archive.subarray(offset, offset + DOCUMENT_ARCHIVE_WORKER_PAGE_BYTES_V1));",
    "      page(offset, archive.byteLength, archive.subarray(offset, offset + DOCUMENT_ARCHIVE_WORKER_PAGE_BYTES_V1), offset === 0 ? roster : undefined);")

p=transfer/"📦️signed-archive/🟦️.ts"
edit(p,"Promise<Uint8Array> {","Promise<{ readonly archive: Uint8Array; readonly blobRoster: Uint8Array }> {")
edit(p,"return await new Promise<Uint8Array>((resolve, reject) => {\n    let archive: Uint8Array | undefined;",
    "return await new Promise<{ readonly archive: Uint8Array; readonly blobRoster: Uint8Array }>((resolve, reject) => {\n"
    "    let archive: Uint8Array | undefined;\n    let blobRoster: Uint8Array | undefined;")
edit(p,"      archive ??= new Uint8Array(message.total);",
    """      if (message.offset === 0) {
        if (message.blobRoster === undefined) { fail(new Error("document-archive.missing-roster")); return; }
        blobRoster = message.blobRoster;
      }
      archive ??= new Uint8Array(message.total);""")
edit(p, "        resolve(archive);", "        resolve({ archive, blobRoster: blobRoster! });")
p=transfer/"🔶️scope/🟦️.tsx"
edit(p,"openPortableArchive, PORTABLE_ARCHIVE_MAGIC_BYTES,","openPortableArchive, PORTABLE_ARCHIVE_MAGIC_BYTES, publishPortableArchive,")
a='import { programRetirementKeepsDocumentV1,'
edit(p,a,'import { decodeArchiveExportRoster } from "../../../../../../📡️spr/🧵️channel/📦️archive/📦️portable/📤️export-roster/🟦️.ts";\n'
    'import { browserBlobPageStore } from "../../../../../../🏪️store/📦️blob/📄️pages/http.ts";\n'+a)
edit(p,'''      let bytes: Uint8Array;
      if (actor === null) {
        if (!owned.handle.readAppDocumentArchive) throw new Error("document-backbone.archive-reader-unavailable");
        bytes = encodeDocumentArchiveBytes(await owned.handle.readAppDocumentArchive(owned.target.instanceId));
      } else {
        const { entry, current } = actor;
        if (entry.scope === undefined) throw new Error("document-backbone.archive-owner-unavailable");
        bytes = await readSignedDocumentArchiveV1(core.ensureBackboneWorker(), entry.scope, entry.clientInstanceId, current, task.signal, task.progress);
        if (!current()) throw new Error("document-backbone.archive-owner-retired");
      }
      task.signal.throwIfAborted();
      downloadMediaExportBytes(file, DOCUMENT_ARCHIVE_MEDIA_TYPE, bytes);''',
    '''      let bytes: Uint8Array, roster: Uint8Array;
      const current = actor?.current ?? (() => core.loadedPluginsRef.current.some(entry => entry.handle === owned.handle)
        && !core.sealedInstancesRef.current.sealed(owned.handle, owned.target.pluginId, owned.target.instanceId)
        && !core.pluginOpInFlightRef.current.has(owned.target.pluginId));
      if (actor === null) {
        const readback=owned.handle.readAppDocumentArchiveReadback;
        if (!readback) throw new Error("document-backbone.archive-reader-unavailable");
        const value = await readback(owned.target.instanceId);
        bytes = encodeDocumentArchiveBytes(value.archive);
        roster = Uint8Array.from(value.blob_roster);
      } else {
        const entry=actor.entry;
        if (entry.scope === undefined) throw new Error("document-backbone.archive-owner-unavailable");
        const signed=await readSignedDocumentArchiveV1(core.ensureBackboneWorker(), entry.scope, entry.clientInstanceId, current, task.signal, task.progress);
        bytes=signed.archive;
        roster=signed.blobRoster;
      }
      task.signal.throwIfAborted();
      if (!current()) throw new Error("document-backbone.archive-owner-retired");
      const roots=roster.length === 0 ? [] : decodeArchiveExportRoster(roster);
      if (roots.length === 0) downloadMediaExportBytes(file, DOCUMENT_ARCHIVE_MEDIA_TYPE, bytes);
      else {
        const already=actor === null ? 0 : bytes.length;
        await publishPortableArchive({
          size:bytes.length,current,
          async read(offset, length, signal) { signal.throwIfAborted(); return bytes.subarray(offset, offset+length); },
        }, roots, browserBlobPageStore(globalThis.location.origin), task.signal,
        await shellSegmentedDownloadSinkFactory(file,DOCUMENT_ARCHIVE_MEDIA_TYPE),
        (done,total)=>task.progress(already+done,already+total));
      }''')
p=renderer/"🧪️tests/🪟️spawned-program-session/📦️signed-archive/🟦️.ts"
edit(p,'worker.reply(first);','worker.reply({ ...first, blobRoster: Uint8Array.of(83, 66, 82, 49, 0, 0) });')
edit(p,'expect(Buffer.from(await result)).toEqual(whole);','const readback=await result;\n    expect(Buffer.from(readback.archive)).toEqual(whole);\n    expect(readback.blobRoster).toEqual(Uint8Array.of(83, 66, 82, 49, 0, 0));')
edit(p,'    expect(worker.requests[1]).toEqual({ ...worker.requests[0], kind: "document-archive-read-cancel" });',
    '    const request=worker.requests[0];\n    if (request?.kind !== "document-archive-read") throw new Error("archive request missing");\n    expect(worker.requests[1]).toEqual({ ...request, kind: "document-archive-read-cancel" });')
anchor = '  it("does not accept role settlement under another scope or client",'
edit(p, anchor, '''  it("refuses a first archive page without its exact roster", async () => {
    const worker = new TestWorker();
    const result = readSignedDocumentArchiveV1(worker as unknown as Worker, fixture.scope, fixture.client, () => true,
      new AbortController().signal, () => {});
    const request = worker.requests[0];
    if (request?.kind !== "document-archive-read") throw new Error("archive request missing");
    const bytes = Uint8Array.from(fixture.tail);
    worker.reply({ ...request, kind: "document-archive-page", offset: 0, total: bytes.length, bytes });
    await expect(result).rejects.toThrow("document-archive.missing-roster");
    expect(worker.requests.at(-1)).toEqual({ ...request, kind: "document-archive-read-cancel" });
  });

'''+anchor)
p=ticket/"draw-archive-read-bounds.test.ts"
edit(p, "    async send(command: unknown) {", "    async send(command: unknown) {")
changes[p] = (changes[p][0], changes[p][1] + """
import { AppChannelClient } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🟦️.ts";
import { AppChannelRequestSequence } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🔢️request-sequence/🟦️.ts";
import { encodeAppFrame } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🎞️frame-codec/🟦️.ts";
import type { AppFrameValue } from "@semio-tech/framework/wire-contracts";
import type { TurnOutcome } from "@semio-tech/framework";

test("paired archive read requires one bounded roster from its own sequence", async () => {
  const marker = { Media: { in_reply_to: 13, port: "semio.document-archive.blob-roster", descriptor: [], data: [83, 66, 82, 49, 0, 0] } };
  const frame = { DocumentArchive: { in_reply_to: 13, archive: { parent_pack: [7], parent_spr: [8], members: [] } } };
  const foreign = { Media: { ...marker.Media, in_reply_to: 12, data: [9] } };
  const read = async (frames: AppFrameValue[]) => {
    let sink!: ReadableStreamDefaultController<TurnOutcome>;
    const outcomes = new ReadableStream<TurnOutcome>({ start(controller) { sink = controller; } });
    const port = {
      outcomes,
      enqueue(instanceId: number) {
        sink.enqueue({ instanceId, frames: frames.map(encodeAppFrame) });
        sink.close();
      },
    };
    const channel = new AppChannelClient(port, new AppChannelRequestSequence(12), 19, "draw");
    try { return await channel.readDocumentArchiveReadback(); } finally { channel.dispose(); }
  };
  const readback = await read([foreign, frame, marker]);
  expect([...readback.blob_roster]).toEqual(marker.Media.data);
  expect([...readback.archive.parent_pack]).toEqual([7]);
  await expect(read([frame, foreign])).rejects.toThrow("archive.blob-roster.missing-receipt");
  await expect(read([frame, marker, marker])).rejects.toThrow("archive.blob-roster.duplicate-receipt");
  await expect(read([frame, { Media: { ...marker.Media, descriptor: [1] } }])).rejects.toThrow("archive.blob-roster.receipt");
});
""")
out=ticket/"archive-export-media-shell.DRAFT.patch"
out.write_text("".join("".join(difflib.unified_diff(
    old.splitlines(keepends=True), new.splitlines(keepends=True), fromfile=f"a/{path}", tofile=f"b/{path}"))
    for path, (old, new) in changes.items()))
print(out)
