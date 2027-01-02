/** 🔁️ "Try again" on a transfer notice after a guest restart: it acts on the successor instance, and the notice is withdrawn while there is none (successor chains checked with SQLite's recursive query as the independent oracle).
 * @see ../../🟦️.ts */
import { DatabaseSync } from "node:sqlite";
import { Blob as NativeBlob, File as NativeFile } from "node:buffer";
import Ajv from "ajv";
import * as React from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { EXPORT_MEDIA_FILE_ACTION_ID } from "@semio-tech/framework";
import { encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { buildScopeState } from "../../../📤️document-transfer-tabs/🔶️scope/🟦️.tsx";
import { decodeArchiveByteFileReferencesV1 } from "../../../📤️document-transfer-tabs/📦️archive-byte-references/🟦️.ts";
import { archiveByteFileRootsV1, archiveByteFileStoreV1 } from "../../../📤️document-transfer-tabs/🫧️byte-files/🟦️.ts";
import { openPortableArchiveBlobV1, stagePortableArchiveBlobV1 } from "../../../../../../../📡️spr/🧵️channel/📦️archive/📦️portable/🌐️browser/🟦️.ts";
import { BYTE_CONTENT_TREE } from "../../../../../../../🏪️store/📦️blob/🌳️closure/🧱️bytes/🟦️.ts";
import attachmentFixture from "../../../📤️document-transfer-tabs/🫧️byte-files/🧪️tests/🔣️.json";
import { TransientNotice, type TransientNoticeViewV1 } from "../../../🍞️transient-notice/🟦️.tsx";
import { GuestSuccessorsV1, guestSuccessorsV1 } from "../../🟦️.ts";
import schema from "../../🧬️schema/🪦️successor-chains/🔣️.json";
import fixture from "../../🧫️fixtures/🪦️successor-chains/🔣️.json";

const picked = vi.hoisted(() => ({ files: [] as File[], downloads: [] as Blob[] }));
const stored = vi.hoisted(() => new Map<string, { bytes: Uint8Array; holder: string }>());
vi.mock("../../../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts", async (original) => ({ ...(await original<object>()), requestFileSelectionV1: async () => picked.files, downloadMediaExportBytes: () => {}, downloadMediaExportBlob: (_name: string, blob: Blob) => picked.downloads.push(blob), shellSegmentedDownloadSinkFactory: async (_name: string, type: string) => {
  const parts: Uint8Array<ArrayBuffer>[] = [];
  return { async write(bytes: Uint8Array) { parts.push(bytes.slice()); }, async close() { picked.downloads.push(new Blob(parts, { type })); }, async abort() { parts.length = 0; } };
} }));
vi.mock("../../../📤️document-transfer-tabs/🫧️byte-files/🟦️.ts", async original => ({
  ...await original<object>(),
  archiveByteFileStoreV1: () => ({
    get: async (hash: string) => stored.get(hash),
    pin: async (holder: string, blobs: readonly { hash: string; bytes: Uint8Array }[]) => {
      for (const blob of blobs) stored.set(blob.hash, { bytes: blob.bytes, holder });
    },
    acknowledge: async (holder: string) => {
      for (const [hash, entry] of stored) if (entry.holder === holder) stored.delete(hash);
    },
  }),
}));
beforeEach(() => { vi.stubGlobal("Blob", NativeBlob); vi.stubGlobal("File", NativeFile); });
afterEach(() => { picked.downloads.length = 0; stored.clear(); vi.unstubAllGlobals(); vi.restoreAllMocks(); });

function shell(options: { byteFile?: typeof attachmentFixture.attachment; beforePublish?: () => Promise<void>; afterPublish?: () => Promise<void> } = {}) {
  const media = { outputPort: "artifact:native", filename: "document.pdf", mediaType: "application/pdf", formatKind: "s.stdio.pdf@1.7" };
  const app = {
    id: "editor",
    io: { artifactSchema: "stdio.txt", ports: [{ id: media.outputPort, direction: "out", kindId: media.formatKind, mediaType: { class: "data", form: "document" } }], exportFormats: [media.formatKind], importFormats: [] },
    actions: [], commands: [
      { id: EXPORT_MEDIA_FILE_ACTION_ID, args: Object.entries(media).map(([id, value]) => ({ id, default: value })) },
      ...(options.byteFile ? [{ id: "importFile", args: [{ id: "fileReferenceAbove", schema: { max: 193512 } }] }] : []),
    ], windowKinds: [], modes: [], breadcrumb: [],
  };
  const archive = { parent_pack: new Uint8Array([1]), parent_spr: new Uint8Array([2]), members: [] };
  let nextInstance = 9;
  const handle = {
    pluginId: "bim",
    manifest: { apps: [app] },
    createApp: vi.fn(async () => nextInstance++),
    destroyApp: vi.fn(async () => {}),
    readAppDocumentArchive: vi.fn(async (_instanceId: number) => archive),
    loadAppDocumentArchive: vi.fn(async (_instanceId: number, _archive: typeof archive) => {}),
    copyAppDocumentArchive: vi.fn(async (_instanceId: number, _archive: typeof archive) => {}),
    readDecodedState: vi.fn(async (_instanceId: number, _query: unknown) => ({
      version: 1,
      references: options.byteFile ? [`${options.byteFile.root}:${options.byteFile.byteSize}b`] : [],
    })),
    readAppDocumentIdentity: vi.fn(async (instanceId: number): Promise<never> => { throw new Error(`no actor for instance ${instanceId}`); }),
  };
  const session = { pluginId: "bim", app, instanceId: 7, viewState: {} };
  const sessionRef = { current: session };
  const notices: { code: string; action: TransientNoticeViewV1["action"] }[] = [];
  const core = {
    hostMode: false, hostAppId: "host", landingAppId: "landing", resolveSyncTargetSession: () => session,
    session, sessionRef, uiLocaleRef: { current: "en" }, loadedPlugins: [{ handle }], loadedPluginsRef: { current: [{ handle }] }, pluginOpInFlightRef: { current: new Set<string>() },
    spacePrograms: [], historyStore: { get: () => ({}) }, dispatch: () => {}, directBrowserActorForSession: () => null,
    adoptPreparedPrimarySession: vi.fn(async (_appId: string, prepared: { instanceId: number; onPublished: () => void }) => {
      await options.beforePublish?.();
      sessionRef.current = { ...session, instanceId: prepared.instanceId };
      prepared.onPublished();
      await options.afterPublish?.();
    }),
    persistProgramDocumentRef: { current: async () => {} }, openDocumentSessionsRef: { current: new Map() },
    documentTransferFlightRef: { current: false }, documentTransfersRef: { current: new Map() }, documentTransferTasksRef: { current: [] }, taskManagerListenersRef: { current: new Set() },
    showTransientNoticeRef: { current: (_text: string, _kind: string, code: string, action: TransientNoticeViewV1["action"]) => void notices.push({ code, action }) },
  };
  const restart = () => {
    guestSuccessorsV1.lost(handle, 7);
    guestSuccessorsV1.adopted(handle, 7, 8);
    sessionRef.current = { ...session, instanceId: 8 };
  };
  return { archive, handle, session, sessionRef, notices, restart, state: buildScopeState({ core: { ...core, scope: { ownsPage: false }, backboneWorkerRef: { current: null }, openKeptDocumentRef: { current: null } }, currentOwner: (owner: { pluginId: string; instanceId: number }) => owner.pluginId === sessionRef.current.pluginId && owner.instanceId === sessionRef.current.instanceId } as unknown as Parameters<typeof buildScopeState>[0]) };
}

const shown = (action: TransientNoticeViewV1["action"]) => renderToStaticMarkup(<TransientNotice notice={{ id: 1, message: "failed", kind: "error", action }} closeLabel="Close" onClose={() => {}} />);
const transfer = () => ({ signal: new AbortController().signal, progress() {} });
const references = (file?: typeof attachmentFixture.attachment) => decodeArchiveByteFileReferencesV1({ version: 1, references: file ? [`${file.root}:${file.byteSize}b`] : [] });
async function portableFile(archive: Uint8Array, file?: typeof attachmentFixture.attachment): Promise<File> {
  const blob = await stagePortableArchiveBlobV1(archive, archiveByteFileRootsV1(references(file)), BYTE_CONTENT_TREE, async () => file ? new TextEncoder().encode(file.text) : undefined, transfer());
  return new File([blob], "house.semio-archive");
}

describe("retrying a document transfer after a guest restart", () => {
  it("follows the shared successor chains, and SQLite finds the same current instance", () => {
    expect(new Ajv({ strict: true, allowUnionTypes: true }).compile(schema)(fixture)).toBe(true);
    const database = new DatabaseSync(":memory:");
    database.exec("CREATE TABLE link(instance INTEGER PRIMARY KEY, successor INTEGER)");
    for (const chain of fixture.cases) {
      const owner = {}, successors = new GuestSuccessorsV1();
      database.exec("DELETE FROM link");
      for (const event of chain.events) {
        if (event.successor === null) successors.lost(owner, event.instance);
        else successors.adopted(owner, event.instance, event.successor);
        database.prepare("INSERT OR REPLACE INTO link VALUES (?, ?)").run(event.instance, event.successor);
      }
      const last = database.prepare("WITH RECURSIVE walk(instance, step) AS (SELECT ?, 0 UNION ALL SELECT link.successor, step + 1 FROM walk JOIN link ON link.instance = walk.instance) SELECT instance FROM walk ORDER BY step DESC LIMIT 1").get(chain.asked) as { instance: number | null };
      expect(successors.current(owner, chain.asked), chain.name).toBe(chain.current);
      expect(last.instance, chain.name).toBe(chain.current);
    }
    database.close();
  });

  it("exports the document of the successor", async () => {
    const view = shell();
    vi.spyOn(console, "error").mockImplementation(() => {});
    view.handle.readAppDocumentArchive.mockRejectedValueOnce(new Error("no actor for instance 7"));
    await view.state.exportDocumentArchive();
    view.restart();
    view.notices[0]!.action!.run();
    await vi.waitFor(() => expect(view.notices.map((notice) => notice.code)).toEqual(["shell.documentTransfer.export-failed", "shell.documentTransfer.exported"]));
    expect(view.handle.readAppDocumentArchive.mock.calls.map(([instanceId]) => instanceId)).toEqual([7, 8]);
    expect(picked.downloads).toHaveLength(1);
    const portable = await openPortableArchiveBlobV1(picked.downloads[0]!, transfer());
    expect(portable.archive).toEqual(encodeDocumentArchiveBytes({ parent_pack: new Uint8Array([1]), parent_spr: new Uint8Array([2]), members: [] }));
    await portable.restore([], BYTE_CONTENT_TREE, { async get() { return undefined; }, async put() {} }, transfer().signal);
  });

  it("streams the media file of the successor", async () => {
    const view = shell();
    vi.spyOn(console, "error").mockImplementation(() => {});
    await view.state.exportMediaFile(view.session as never, () => view.sessionRef.current.instanceId === 7, EXPORT_MEDIA_FILE_ACTION_ID);
    view.restart();
    view.notices[0]!.action!.run();
    await vi.waitFor(() => expect(view.notices).toHaveLength(2));
    expect(view.handle.readAppDocumentIdentity.mock.calls.map(([instanceId]) => instanceId)).toEqual([7, 8]);
  });

  it("imports the picked file beside the successor", async () => {
    const view = shell();
    vi.spyOn(console, "warn").mockImplementation(() => {});
    const archive = encodeDocumentArchiveBytes({ parent_pack: new Uint8Array([1]), parent_spr: new Uint8Array([2]), members: [] });
    picked.files = [await portableFile(archive)];
    view.handle.copyAppDocumentArchive.mockRejectedValueOnce(new Error("no actor for instance 7"));
    await view.state.importDocumentArchive();
    view.restart();
    view.notices[0]!.action!.run();
    await vi.waitFor(() => expect(view.notices.map((notice) => notice.code)).toEqual(["shell.documentTransfer.import-failed", "shell.documentTransfer.imported"]));
    expect(view.sessionRef.current.instanceId).toBe(10);
  });

  it("exports attachments from a disposable instance loaded with the exact captured archive", async () => {
    const row = attachmentFixture.attachment;
    await archiveByteFileStoreV1().pin("export-test", [{ hash: row.root, bytes: new TextEncoder().encode(row.text), mediaType: "application/octet-stream" }]);
    try {
      const view = shell({ byteFile: row });
      await view.state.exportDocumentArchive();
      expect(view.notices.map(notice => notice.code)).toEqual(["shell.documentTransfer.exported"]);
      expect(view.handle.loadAppDocumentArchive.mock.calls).toEqual([[9, view.archive, expect.any(AbortSignal), expect.any(Function)]]);
      expect(view.handle.readDecodedState).toHaveBeenCalledWith(9, { part: "archive-byte-references-v1" });
      expect(view.handle.destroyApp).toHaveBeenCalledWith(9);
      const portable = await openPortableArchiveBlobV1(picked.downloads[0]!, transfer());
      expect(portable.archive).toEqual(encodeDocumentArchiveBytes(view.archive));
      const restored = new Map<string, Uint8Array>();
      await portable.restore(archiveByteFileRootsV1(references(row)), BYTE_CONTENT_TREE, { async get(hash) { return restored.get(hash); }, async put(hash, bytes) { restored.set(hash, bytes); } }, transfer().signal);
      expect(new TextDecoder().decode(restored.get(row.root))).toBe(row.text);
    } finally { await archiveByteFileStoreV1().acknowledge("export-test"); }
  });

  it("pins the imported exact attachments before publishing the replacement instance", async () => {
    const row = attachmentFixture.differentAttachment;
    const observed = vi.fn(async () => {
      const restored = await archiveByteFileStoreV1().get(row.root);
      expect(restored && new TextDecoder().decode(restored.bytes)).toBe(row.text);
    });
    const view = shell({ byteFile: row, beforePublish: observed });
    const archive = encodeDocumentArchiveBytes(view.archive);
    picked.files = [await portableFile(archive, row)];
    await view.state.importDocumentArchive();
    expect(view.notices.map(notice => notice.code)).toEqual(["shell.documentTransfer.imported"]);
    expect(observed).toHaveBeenCalledOnce();
    expect(view.handle.readDecodedState).toHaveBeenCalledWith(9, { part: "archive-byte-references-v1" });
    expect(view.sessionRef.current.instanceId).toBe(10);
  });

  it("releases staged attachments when the replacement cannot be published", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => {});
    const row = attachmentFixture.differentAttachment;
    const view = shell({ byteFile: row, beforePublish: async () => { throw new Error("publication refused"); } });
    const archive = encodeDocumentArchiveBytes(view.archive);
    picked.files = [await portableFile(archive, row)];
    await view.state.importDocumentArchive();
    expect(view.notices.map(notice => notice.code)).toEqual(["shell.documentTransfer.import-failed"]);
    expect(view.handle.destroyApp).toHaveBeenCalledWith(9);
    expect(view.handle.destroyApp).toHaveBeenCalledWith(10);
    expect(await archiveByteFileStoreV1().get(row.root)).toBeUndefined();
    expect(view.sessionRef.current.instanceId).toBe(7);
  });

  it("keeps published attachments if a later switch step fails", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => {});
    vi.spyOn(console, "error").mockImplementation(() => {});
    const row = attachmentFixture.differentAttachment;
    const view = shell({ byteFile: row, afterPublish: async () => { throw new Error("post-publication failure"); } });
    picked.files = [await portableFile(encodeDocumentArchiveBytes(view.archive), row)];
    expect(await view.state.importDocumentArchive()).toBeUndefined();
    expect(view.sessionRef.current.instanceId).toBe(10);
    expect(view.handle.destroyApp).toHaveBeenCalledWith(9);
    expect(view.handle.destroyApp).not.toHaveBeenCalledWith(10);
    expect(console.error).toHaveBeenCalledWith("[os-shell] opened program post-publication step failed", expect.any(Error));
    expect(await archiveByteFileStoreV1().get(row.root)).toBeDefined();
    expect(view.notices.map(notice => notice.code)).toEqual(["shell.documentTransfer.imported"]);
    expect(view.notices[0]!.action).toBeUndefined();
  });

  it("withdraws the notice while the failed instance has no successor", async () => {
    const view = shell();
    vi.spyOn(console, "error").mockImplementation(() => {});
    view.handle.readAppDocumentArchive.mockRejectedValueOnce(new Error("no actor for instance 7"));
    await view.state.exportDocumentArchive();
    const { action } = view.notices[0]!;
    expect(shown(action)).toContain("failed");
    guestSuccessorsV1.lost(view.handle, 7);
    expect(shown(action)).toBe("");
    action!.run();
    expect(view.handle.readAppDocumentArchive).toHaveBeenCalledTimes(1);
    guestSuccessorsV1.adopted(view.handle, 7, 8);
    expect(shown(action)).toContain("failed");
  });
});

it("does not download an archive when a close export is cancelled during capture", async () => {
  const view = shell(), cancel = new AbortController();
  let finish!: (archive: typeof view.archive) => void, started!: () => void;
  const capturing = new Promise<void>(resolve => { started = resolve; });
  view.handle.readAppDocumentArchive.mockImplementationOnce(async () => { started(); return new Promise(resolve => { finish = resolve; }); });
  const saving = view.state.exportDocumentArchive({ handle: view.handle as never, target: view.session as never, signal: cancel.signal });
  await capturing;
  cancel.abort();
  finish(view.archive);
  expect(await saving).toBe("failed");
  expect(picked.downloads).toHaveLength(0);
  expect(view.notices.map(notice => notice.code)).toContain("shell.documentTransfer.export-cancelled");
});
