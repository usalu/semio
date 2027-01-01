/** 🐚️ The person's way on, through the real shell event handler and read-back route: unreadable, choice, edit, reload. @see ../../🟦️.ts */
import { Blob as NodeBlob } from "node:buffer";
import { decodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";
import { FolderArchivePersistenceV1, FolderReadBackRouteV1 } from "../../../../🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts";
import { createDocumentLoadGateV1 } from "../../../../⏳️document-load-gate/🟦️.ts";
import { createDocumentSwitchesV1 } from "../../../../🔀️document-switch/🟦️.ts";
import { handleDocumentEventMessage } from "../../../../🧵️backbone-worker/📬️document-event-messages/🟦️.ts";
import { unloadedDocumentsV1 } from "../../../🟦️.ts";
import { documentOpeningV1 } from "../../../../🛟️browser-recovery/🟦️.ts";
import { folderStoredDocumentsV1 } from "../../🟦️.ts";
import { archiveOf, contentOf, FakeFolder } from "../🫙️folder/🟦️.ts";

const downloads = vi.hoisted(() => [] as { name: string; blob: Blob }[]);
vi.mock("../../../../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts", async original => ({
  ...await original<object>(),
  downloadMediaExportBlob: (name: string, blob: Blob) => downloads.push({ name, blob }),
  downloadMediaExportBytes: (name: string, type: string, bytes: Uint8Array<ArrayBuffer>) => downloads.push({ name, blob: new Blob([bytes], { type }) }),
}));

async function expectPortableDownload(content: string): Promise<void> {
  const downloaded = downloads.at(-1)!;
  expect(downloaded.name.endsWith(".semio-archive")).toBe(true);
  const bytes = Buffer.from(await downloaded.blob.arrayBuffer());
  expect(bytes.subarray(0, 8).toString("ascii")).toBe("SEMIOAP1");
  expect(bytes.readBigUInt64BE(8)).toBe(BigInt(bytes.length - 16));
  expect(contentOf(new Uint8Array(bytes.subarray(16)))).toBe(content);
}

/** 🐚️ One visit of the shell: a program, its documents and the real event handler over the folder. */
class Visit {
  content: string;
  readonly sessions = { current: new Map<string, any>() };
  readonly remembered: string[] = [];
  #clients = 0;

  readonly folder: FakeFolder;
  identity: string;

  constructor(folder: FakeFolder, identity: string, content: string) {
    this.folder = folder;
    this.identity = identity;
    this.content = content;
  }

  readonly plugin = {
    pluginId: "bim",
    readAppDocumentArchive: async () => decodeDocumentArchiveBytes(archiveOf(this.content)),
    readAppDocumentIdentity: async () => ({ app_instance_id: 1, parent_document_id: this.identity }),
    mergeAppDocumentArchive: async () => ({ kind: "merged" as const, merged: 0, ahead: 1 }),
  };

  readonly session = { pluginId: "bim", instanceId: 1, app: { id: "s.bim.house@1/*#editor", label: { en: "House" } } };

  readonly core = {
    sessionRef: { current: this.session },
    documents: { takesLoadedArchiveV1: () => false, documentSwitchesV1: createDocumentSwitchesV1() },
    keyboard: { held: { finishFor: async () => {} } },
    documentLoadGateRef: { current: createDocumentLoadGateV1() },
    localDocumentOwnerRegistry: { acquire: () => ({}) },
    localSourceRevisions: { acquire: () => null },
    documentTransferRef: { current: { notifyDocumentTransfer: () => {}, trackDocumentTransfer: () => ({ signal: new AbortController().signal, progress: () => {}, finish: () => {} }) } },
    shellStateRef: { current: { sync: { syncBackboneUri: null } } },
    closeDocumentRef: { current: (key: string) => void this.sessions.current.delete(key) },
    openDocumentRef: { current: async (reference: { documentId: string }, _bindings?: unknown, target?: { programHoldsDocument?: boolean }) => this.open(reference.documentId, target?.programHoldsDocument === true) },
    keptDocumentFolderRef: { current: (binding: { documentId: string }) => void this.remembered.push(binding.documentId) },
  };

  async open(documentId: string, holdsDocument = false) {
    const clientInstanceId = `client-${(this.#clients += 1)}`;
    const stored = folderStoredDocumentsV1("/data", this.folder.request);
    const persistence = new FolderArchivePersistenceV1(async () => {
      await stored.read(documentId);
      await stored.write(documentId, archiveOf(this.content));
    });
    const entry = { documentId, clientInstanceId, plugin: this.plugin, session: this.session, openingReference: { documentId, schema: "s" }, persistenceBindings: [{ kind: "folder", dataClass: "persistedLocalOnly", path: "/data" }], persistence, readBack: new FolderReadBackRouteV1(persistence, holdsDocument), creationMount: null, rejectReady: () => {} };
    this.sessions.current.set(documentId, entry);
    const archive = await stored.read(documentId);
    if (archive === null) await entry.readBack.absent();
    else this.deliver(entry, archive);
    await settle();
    return { committed: true as const, runtimeKey: documentId, clientInstanceId };
  }

  deliver(entry: { documentId: string; clientInstanceId: string }, archive: Uint8Array): void {
    handleDocumentEventMessage({
      openDocumentSessionsRef: this.sessions,
      message: { kind: "event", documentId: entry.documentId, clientInstanceId: entry.clientInstanceId, event: { kind: "documentArchiveReplaced", archive } },
      core: this.core,
      uiTerminologyRef: { current: "native" },
      uiLocaleRef: { current: "en" },
      showTransientNoticeRef: { current: () => {} },
      closeDocumentRef: this.core.closeDocumentRef,
      documentArchivePorts: () => ({
        load: async (archived: { parent_pack: ArrayLike<number> }) => {
          const content = new TextDecoder().decode(new Uint8Array(archived.parent_pack));
          if (content.startsWith("old:")) throw new Error("plugin.document-load.history-invalid");
          this.content = content;
          return true;
        },
        history: async () => {},
        refresh: async () => {},
      }),
      rebootstrapDiscardedSessionsRef: { current: new Map() },
      setBootstrapUiByDocument: () => {},
      dispatch: () => {},
    } as unknown as Parameters<typeof handleDocumentEventMessage>[0]);
  }
}

const settle = () => new Promise((resolve) => setTimeout(resolve, 20));
const rows = () => unloadedDocumentsV1.rows();

describe("the person's way on", () => {
  const originalFetch = globalThis.fetch;
  beforeEach(() => {
    vi.stubGlobal("Blob", NodeBlob);
  });
  afterEach(() => {
    vi.unstubAllGlobals();
    downloads.length = 0;
    globalThis.fetch = originalFetch;
    for (const row of rows()) unloadedDocumentsV1.patch(row, { kept: undefined });
    for (const row of rows()) unloadedDocumentsV1.loaded(row.documentId, row.folders);
  });

  for (const identity of ["house", "fresh"])
    test(`unreadable, choice, edit and reload (shown document ${identity})`, async () => {
      const folder = new FakeFolder({ house: "old:A" });
      globalThis.fetch = folder.request;
      const first = new Visit(folder, identity, "new");
      await first.open("house");
      expect(rows()).toHaveLength(1);
      expect(folder.writes).toEqual([]);
      expect(unloadedDocumentsV1.holds("/data", "house")).toBe(true);
      expect(documentOpeningV1.get()).toMatchObject({ kind: "failed", documentId: "house" });
      expect(first.sessions.current.has("house")).toBe(false);
      expect(rows()[0]!.keep).toBeDefined();
      expect(rows()[0]!.copy).toBeDefined();

      first.content = "new, gathered";
      rows()[0]!.copy!();
      await vi.waitFor(() => expect(downloads).toHaveLength(1));
      await expectPortableDownload("new, gathered");
      rows()[0]!.keep!();
      await vi.waitFor(() => expect(rows()[0]?.kept).toBeDefined());
      expect(rows()).toHaveLength(1);
      expect(rows()[0]).toMatchObject({ keeping: false, kept: { name: "house.kept-2026-12-24".replace("2026-12-24", new Date().toISOString().slice(0, 10)) } });
      expect(rows()[0]!.keep).toBeUndefined();
      expect(documentOpeningV1.get()).toBeNull();
      expect(unloadedDocumentsV1.holds("/data", "house")).toBe(false);
      expect(first.remembered).toEqual([identity]);
      expect(folder.contents()[identity]).toBe("new, gathered");

      first.content = "new, gathered, edited";
      await first.sessions.current.get(identity).persistence.published();
      expect(folder.contents()[identity]).toBe("new, gathered, edited");
      expect(folder.contents()[rows()[0]!.kept!.name]).toBe("old:A");
      rows()[0]!.kept!.download();
      await vi.waitFor(() => expect(downloads).toHaveLength(2));
      await expectPortableDownload("old:A");

      for (const row of rows()) unloadedDocumentsV1.dismiss(row);
      for (const row of rows()) unloadedDocumentsV1.patch(row, { kept: undefined });
      unloadedDocumentsV1.loaded("house", ["/data"]);
      const second = new Visit(folder, "boot", "empty");
      await second.open(identity);
      expect(second.content).toBe("new, gathered, edited");
      expect(rows()).toEqual([]);
    });

  test("stored bytes that are no archive at all are offered the same way out", async () => {
    const folder = new FakeFolder({});
    folder.entries.set("house", { bytes: new Uint8Array([1, 2, 3]), version: 1 });
    globalThis.fetch = folder.request;
    const visit = new Visit(folder, "house", "new");
    const persistence = new FolderArchivePersistenceV1(async () => {});
    const entry = { documentId: "house", clientInstanceId: "c", plugin: visit.plugin, session: visit.session, openingReference: { documentId: "house", schema: "s" }, persistenceBindings: [{ kind: "folder", dataClass: "persistedLocalOnly", path: "/data" }], persistence, creationMount: null };
    visit.sessions.current.set("house", entry);
    handleDocumentEventMessage({
      openDocumentSessionsRef: visit.sessions,
      message: { kind: "event", documentId: "house", clientInstanceId: "c", event: { kind: "status", persisted: false, pendingMutations: 0, remote: { kind: "detached" }, writeFailure: { code: "folder-unreadable" } } },
      core: visit.core,
      uiTerminologyRef: { current: "native" },
      uiLocaleRef: { current: "en" },
      dispatch: () => {},
    } as unknown as Parameters<typeof handleDocumentEventMessage>[0]);
    await settle();
    expect(rows()).toHaveLength(1);
    rows()[0]!.keep!();
    await settle();
    await settle();
    expect(contentOf(folder.entries.get("house")!.bytes)).toBe("new");
    expect([...folder.entries.get(rows()[0]!.kept!.name)!.bytes]).toEqual([1, 2, 3]);
    rows()[0]!.kept!.download();
    await vi.waitFor(() => expect(downloads).toHaveLength(1));
    expect(downloads[0]!.name.endsWith(".bin")).toBe(true);
    expect([...new Uint8Array(await downloads[0]!.blob.arrayBuffer())]).toEqual([1, 2, 3]);
  });
});
