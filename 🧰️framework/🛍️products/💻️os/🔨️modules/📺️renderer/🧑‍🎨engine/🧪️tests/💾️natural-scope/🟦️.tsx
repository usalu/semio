/** 💾️ Actual scope integration with controlled persistence ports. */
import { afterEach, expect, it, vi } from "vitest";
import { fireEvent, render } from "@testing-library/react";
import { TransientNotice } from "../../🧱️elements/🏛️ShellHost/🍞️transient-notice/🟦️.tsx";
import Ajv from "ajv";
import { PAGED_BLOB_BYTES } from "../../../../🏪️store/📦️blob/📄️pages/🟦️.ts";
import { decodeBackboneWorkerRequest } from "@semio-tech/framework/backbone";
import { SemioFaultError, EXPORT_MEDIA_FILE_ACTION_ID, OPEN_ARTIFACT_FILE_ACTION_ID, SAVE_ARTIFACT_FILE_ACTION_ID } from "@semio-tech/framework";
import { encodePackValue } from "@semio-tech/framework/packs";
import { DOCUMENT_ARCHIVE_MAXIMUM_BYTES, encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { NATURAL_FILE_BROWSER_READ_CHUNK_BYTES_V1 } from "../../🧱️elements/🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";
import { SAVED_DOCUMENT_MAXIMUM_BYTES_V1 } from "../../🧱️elements/🛠️ShellHelpers/💾️saved-state/📏️document-size/🟦️.ts";
import { FolderArchivePersistenceV1 } from "../../🧱️elements/🏛️ShellHost/🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts";
import { buildScopeState } from "../../🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx";
import { programHistoryKeyV1 } from "../../🧱️elements/🏛️ShellHost/🪟️spawned-program/🟦️.ts";
import { EMPTY_SHELL_HISTORY_PROJECTION_V1 } from "../../🧱️elements/🛠️ShellHelpers/🔩️plumbing/🟦️.ts";
import fixture from "./🔣️.json";
import opened from "../../🧱️elements/🏛️ShellHost/📂️opened-program/🔣️.json";

if (!Blob.prototype.arrayBuffer) Blob.prototype.arrayBuffer = function () { return new Promise((resolve, reject) => { const reader = new FileReader(); reader.onload = () => resolve(reader.result as ArrayBuffer); reader.onerror = () => reject(reader.error); reader.readAsArrayBuffer(this); }); };

const browserStoreFlag = vi.hoisted(() => ({ enabled: false }));
vi.mock("../../🧱️elements/🏛️ShellHost/🔐️identity-binding/🟦️.ts", async original => ({ ...await original<object>(), readViteSEnv: (name: string) => name === "VITE_S_BROWSER_STORE" && browserStoreFlag.enabled ? "1" : undefined }));
const selection = vi.hoisted(() => ({ files: [] as File[], downloads: [] as string[], segmented: [] as number[][], aborted: false }));
vi.mock("../../🧱️elements/🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts", async importOriginal => ({ ...await importOriginal<object>(), downloadMediaExportBytes: (file: string) => { selection.downloads.push(file); }, shellSegmentedDownloadSinkFactory: async (file: string) => ({ write: async (bytes: Uint8Array) => { selection.segmented.push([...bytes]); }, close: async () => { selection.downloads.push(file); }, abort: async () => { selection.aborted = true; } }), requestFileSelectionV1: async () => selection.files }));
vi.mock("../../🧱️elements/🏛️ShellHost/📂️picked-file-opening/🟦️.ts", async importOriginal => ({ ...await importOriginal<object>(), routePickedFileV1: async () => ({ kind: "routed", artifactRef: "s.stdio.txt@utf-8/*", resolution: { format: { extensions: [".txt"] } } }) }));
vi.mock("../../🧱️elements/🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts", async importOriginal => { const original = await importOriginal<typeof import("../../🧱️elements/🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts")>(); return { ...original, naturalFileFormatV1: (app: Parameters<typeof original.naturalFileFormatV1>[0]) => original.naturalFileFormatV1(app) ?? { formatKind: "txt", extension: ".txt", mediaType: "text/plain", binary: false } }; });
vi.mock("../../🧱️elements/🛠️ShellHelpers/📌️panel/🟦️.ts", async importOriginal => ({ ...await importOriginal<object>(), studioPanelFocusingSpawned: (_latest: unknown, spawned: unknown) => spawned }));
afterEach(() => vi.restoreAllMocks());
const deferred = <T,>() => { let resolve!: (value: T) => void; const promise = new Promise<T>(done => { resolve = done; }); return { promise, resolve }; };
const archive = { parent_pack: new Uint8Array([1, 2]), parent_spr: new Uint8Array([3]), members: [] };
const portableArchiveFile = (value: typeof archive = archive): File => { const bytes = encodeDocumentArchiveBytes(value), header = new Uint8Array(16); header.set(new TextEncoder().encode("SEMIOAP1")); new DataView(header.buffer).setBigUint64(8, BigInt(bytes.length)); return new File([header, bytes], "fixture.semio-archive"); };
const document = { documentId: "01900000-0000-7000-8000-000000000001", schema: "stdio.txt", name: "Chosen.txt", storage: "folder" as const, target: "/data/kept", admittedAtMs: 42, surface: { pluginId: "stdio-text", appId: "s.stdio.txt@utf-8/*#editor" } };
function setup(segmented = false, hostMode = true) {
  const calls: string[] = [];
  const media = { outputPort: "artifact:native", filename: "document.pdf", mediaType: "application/pdf", formatKind: "s.stdio.pdf@1.7" };
  const natural = Object.entries({ formatKind: media.formatKind, extension: ".pdf", mediaType: media.mediaType, binary: true }).map(([id, value]) => ({ id, default: value }));
  const commands = segmented ? [{ id: EXPORT_MEDIA_FILE_ACTION_ID, args: Object.entries(media).map(([id, value]) => ({ id, default: value })) }, { id: SAVE_ARTIFACT_FILE_ACTION_ID, args: natural }, { id: OPEN_ARTIFACT_FILE_ACTION_ID, args: natural }] : [];
  const ports = segmented ? [{ id: media.outputPort, direction: "out", kindId: media.formatKind, mediaType: { class: "data", form: "document" } }] : [];
  const app = { id: document.surface.appId, io: { artifactSchema: document.schema, ports, exportFormats: segmented ? [media.formatKind] : [], importFormats: segmented ? [media.formatKind] : [] }, actions: [], commands, windowKinds: [], modes: [], breadcrumb: [] };
  const host = { pluginId: "host", app: { id: "host" }, instanceId: 1, viewState: {} };
  const handle = {
    pluginId: document.surface.pluginId,
    createApp: vi.fn(async (..._args: unknown[]) => { calls.push("create"); return 7; }),
    importAppMedia: vi.fn(async (..._args: unknown[]) => { calls.push("import"); }),
    readAppDocumentIdentity: vi.fn(async (instanceId: number) => ({ app_instance_id: instanceId, parent_document_id: document.documentId })),
    readAppDocumentArchive: vi.fn(async () => archive),
    loadAppDocumentArchive: vi.fn(async (..._args: unknown[]) => { calls.push("load"); }),
    copyAppDocumentArchive: vi.fn(async (..._args: unknown[]) => {}),
    destroyApp: vi.fn(async () => { calls.push("destroy"); }),
    exportAppMedia: vi.fn(async (..._args: unknown[]) => { calls.push("export"); return { descriptor: encodePackValue({ portId: "artifact:native", kindId: "txt", wire: { kind: "binary", format_kind: "txt" } }), data: new Uint8Array([65]) }; }),
  };
  const target = { pluginId: handle.pluginId, app, instanceId: 7, viewState: {} };
  const worker = { postMessage: vi.fn((_message: unknown) => {}) };
  const onAction = vi.fn(async (action: { action: string }) => { calls.push(action.action); return { kind: "applied" }; });
  const core = {
    treeWindowSchedulerRef: { current: { deferResourceContinuations: vi.fn(() => vi.fn()) } },
    pluginOpInFlightRef: { current: new Set<string>() },
    dispatch: vi.fn(),
    programRetirementsInFlightRef: { current: new Set<Promise<unknown>>() },
    openSecretPrompts: { request: vi.fn(async () => null) },
    scope: { ownsPage: false },
    documents: { browserWriteGoneV1: (binding: Readonly<{ kind: string }>) => binding.kind === "browser" },
    persistProgramDocumentRef: { current: async (..._args: unknown[]) => {} },
    openKeptDocumentRef: { current: async (..._args: unknown[]) => false },
    historyStore: { get: () => ({}) as Record<string, unknown> }, identityRef: { current: null },
    sealedInstancesRef: { current: { sealed: vi.fn(() => false) } },
    contributorInstancesRef: { current: new Map() }, activeWindowIdRef: { current: null }, spawnedIdsRef: { current: [] },
    extraWindowInstancesRef: { current: [] },
    onAction, onActionRef: { current: onAction },
    hostMode, hostAppId: "host", landingAppId: "landing", resolveSyncTargetSession: () => target,
    captureProgramEffectOwner: (program: typeof target) => ({ session: program, plugin: handle, source: { pluginId: program.pluginId, appId: program.app.id, instanceId: program.instanceId }, presentation: null, creationCatalog: null, inputSeq: null }),
    isCurrentEffectOwner: (owner: { session: typeof target; plugin: typeof handle }) => owner.plugin === handle && owner.session.instanceId === target.instanceId,
    adoptPreparedPrimarySession: vi.fn(async (appId: string, prepared: { instanceId: number; current: () => boolean; onPublished: () => void }) => {
      calls.push("adopt");
      if (!prepared.current()) return;
      core.sessionRef.current = { pluginId: handle.pluginId, app: { id: appId }, instanceId: prepared.instanceId, viewState: {} };
      prepared.onPublished();
    }),
    ensureBackboneWorker: () => worker, backboneWorkerRef: { current: worker }, localDocumentOwnersRef: { current: new Map() },
    session: host, sessionRef: { current: host }, uiLocaleRef: { current: "en" }, uiLocale: "en",
    uiTerminologyRef: { current: "native" },
    loadedPluginsRef: { current: [{ handle, manifest: { apps: [app] } }] }, loadedPlugins: [{ handle }],
    hostPorts: { formatCatalog: { descriptors: () => [] } }, spacePrograms: [],
    resolveArtifactOpeningWithActivationRef: { current: vi.fn(async () => ({ app: { pluginId: handle.pluginId, appId: app.id } })) },
    localCatalogRef: { current: { documents: [] as typeof document[] } }, localDataDir: "/data",
    writeLocalDocumentRef: { current: vi.fn(async (..._args: unknown[]) => { calls.push("write"); return true; }) },
    readLocalDocumentRef: { current: vi.fn(async () => encodeDocumentArchiveBytes(archive)) },
    openDocumentRef: { current: vi.fn(async (..._args: unknown[]) => { calls.push("attach"); return { runtimeKey: "runtime", clientInstanceId: "client" }; }) },
    closeDocumentRef: { current: vi.fn(() => { calls.push("close"); }) },
    recordLocalCatalogRef: { current: vi.fn(async () => { calls.push("catalog"); return { documents: [document] }; }) },
    documentAttachmentLane: vi.fn(() => ({ drain: async () => { calls.push("drain"); } })),
    openDocumentSessionsRef: { current: new Map() },
    updateSpacePanelFrom: vi.fn((update: (value: object) => unknown) => { calls.push("focus"); update({}); return true; }),
    documentTransferFlightRef: { current: false }, documentTransfersRef: { current: new Map() }, documentTransferTasksRef: { current: [] }, taskManagerListenersRef: { current: new Set() },
    showTransientNoticeRef: { current: vi.fn((_text: string, _kind: string, code: string) => { calls.push(code); }) },
  };
  selection.files = [new File(["hi"], document.name)]; selection.downloads = []; selection.segmented = []; selection.aborted = false;
  return { core, handle, calls, worker, target, state: buildScopeState({ core, currentOwner: (owner: { pluginId: string; instanceId: number }) => owner.pluginId === target.pluginId && owner.instanceId === target.instanceId } as unknown as Parameters<typeof buildScopeState>[0]) };
}
it("validates neutral lifecycle cases using Ajv", () => { expect(new Ajv().validate(fixture.schema, fixture.cases)).toBe(true); });
it("keeps selected metadata and waits for archive, attachment and durable catalog before focus", async () => {
  const view = setup(), ack = deferred<{ documents: typeof document[] }>();
  view.core.recordLocalCatalogRef.current.mockImplementation(async () => { view.calls.push("catalog"); return ack.promise; });
  const pending = view.state.openNaturalFile();
  await vi.waitFor(() => expect(view.calls).toContain("catalog"));
  expect(view.calls.filter(call => ["import", "write", "attach", "catalog", "focus"].includes(call))).toEqual(fixture.expectedBeforeAck);
  expect(view.calls).not.toContain("shell.documentTransfer.file-opened");
  const admission = view.core.writeLocalDocumentRef.current.mock.calls[0]![0] as unknown as { document: typeof document };
  expect(admission.document).toMatchObject({ documentId: document.documentId, name: document.name, surface: document.surface });
  ack.resolve({ documents: [document] }); await pending;
  expect(view.calls.slice(-2)).toEqual(fixture.expectedPublished);
});
it("refuses duplicate identity before any archive write", async () => {
  const view = setup(); view.core.localCatalogRef.current.documents = [document];
  await view.state.openNaturalFile();
  expect(view.core.writeLocalDocumentRef.current).not.toHaveBeenCalled();
  expect(view.handle.destroyApp).toHaveBeenCalledWith(7);
  expect(view.calls).not.toContain("focus");
});
it("reopens the same saved UUID and surface, and focuses an existing owner without reading", async () => {
  const view = setup(); view.core.localCatalogRef.current.documents = [document];
  await view.state.openKeptFile(document, new AbortController().signal);
  expect(view.handle.createApp).toHaveBeenCalledWith(document.surface.appId);
  expect(view.handle.loadAppDocumentArchive.mock.calls[0]?.[1]).toEqual(archive);
  expect(view.core.openDocumentRef.current.mock.calls[0]?.[0]).toEqual({ documentId: document.documentId, schema: document.schema });
  view.core.openDocumentSessionsRef.current.set(document.documentId, { plugin: view.handle, session: { app: view.core.loadedPluginsRef.current[0]!.manifest.apps[0], instanceId: 9 }, persistence: { writable: true } });
  view.core.readLocalDocumentRef.current.mockClear(); view.handle.createApp.mockClear();
  await view.state.openKeptFile(document, new AbortController().signal);
  expect(view.handle.createApp).not.toHaveBeenCalled(); expect(view.core.readLocalDocumentRef.current).not.toHaveBeenCalled();
});
for (const failure of ["load", "identity", "stale", "cancel"] as const) it("retires failed reopening: " + failure, async () => {
  const view = setup(), abort = new AbortController(); view.core.localCatalogRef.current.documents = [document];
  view.handle.loadAppDocumentArchive.mockImplementation(async () => {
    if (failure === "load") throw Error("bad archive");
    if (failure === "identity") view.handle.readAppDocumentIdentity.mockResolvedValue({ app_instance_id: 7, parent_document_id: "different" });
    if (failure === "stale") view.core.sessionRef.current = { ...view.core.sessionRef.current, instanceId: 99 };
    if (failure === "cancel") abort.abort();
  });
  await view.state.openKeptFile(document, abort.signal);
  expect(view.calls.filter(call => fixture.expectedFailureCleanup.includes(call))).toEqual(fixture.expectedFailureCleanup);
  expect(view.calls).not.toContain("focus");
  expect(view.core.documentTransferFlightRef.current).toBe(false);
});
it("imports a picked archive as an independent copy", async () => {
  const view = setup();
  selection.files = [portableArchiveFile()];
  await view.state.importDocumentArchive();
  expect(view.handle.copyAppDocumentArchive).toHaveBeenCalledOnce();
  expect(view.handle.copyAppDocumentArchive.mock.calls[0]?.[1]).toEqual(archive);
  expect(view.handle.loadAppDocumentArchive).not.toHaveBeenCalled();
  expect(view.calls).toContain("shell.documentTransfer.imported");
});

it("reads byte references from the picked archive under its own identity, because the copy takes a new one", async () => {
  const view = setup(), read = vi.fn(async (..._args: unknown[]) => ({ version: 1, references: [] }));
  Object.assign(view.handle, { readDecodedState: read });
  view.core.loadedPluginsRef.current[0]!.manifest.apps[0]!.commands = [{ id: "import-mesh", args: [{ id: "fileReferenceAbove", schema: { max: 750_000 } }] }] as never;
  selection.files = [portableArchiveFile()];
  await view.state.importDocumentArchive();
  expect(view.handle.loadAppDocumentArchive.mock.calls[0]?.[1]).toEqual(archive);
  expect(read).toHaveBeenCalledOnce();
  expect(view.handle.loadAppDocumentArchive.mock.invocationCallOrder[0]!).toBeLessThan(view.handle.copyAppDocumentArchive.mock.invocationCallOrder[0]!);
  expect(read.mock.invocationCallOrder[0]!).toBeLessThan(view.handle.copyAppDocumentArchive.mock.invocationCallOrder[0]!);
  expect(view.calls).toContain("shell.documentTransfer.imported");
});

it("refuses an archive import when copy is unavailable", async () => {
  const view = setup();
  selection.files = [portableArchiveFile()];
  Object.assign(view.handle, { copyAppDocumentArchive: undefined });
  vi.spyOn(console, "warn").mockImplementation(() => undefined);
  await view.state.importDocumentArchive();
  expect(view.handle.loadAppDocumentArchive).not.toHaveBeenCalled();
  expect(view.handle.createApp).not.toHaveBeenCalled();
  expect(view.calls).toContain("shell.documentTransfer.import-failed");
});

it("reports the archive failure while the imported instance is still retiring", async () => {
  const view = setup();
  const cleanup = deferred<void>();
  selection.files = [portableArchiveFile()];
  view.handle.copyAppDocumentArchive.mockRejectedValueOnce(new Error("archive initialization failed"));
  view.handle.destroyApp.mockImplementation(async () => {
    view.calls.push("destroy");
    await cleanup.promise;
  });
  vi.spyOn(console, "warn").mockImplementation(() => undefined);
  const importing = view.state.importDocumentArchive();
  try {
    await vi.waitFor(() => expect(view.handle.destroyApp).toHaveBeenCalledWith(7));
    expect(view.calls).toEqual(fixture.archiveFailureBeforeRetirement);
    expect(view.handle.copyAppDocumentArchive.mock.calls[0]?.[1]).toEqual(archive);
    expect(view.core.documentTransferFlightRef.current).toBe(true);
  } finally {
    cleanup.resolve();
    await importing;
  }
  expect(view.core.documentTransferFlightRef.current).toBe(false);
});

it("correlates a cancelled guest archive operation to its actual task", async () => {
  expect(new Ajv().validate(fixture.archiveTaskWitnessSchema, fixture.archiveTaskWitness)).toBe(true);
  const view = setup();
  selection.files = [portableArchiveFile()];
  const seen: { id: string; archiveLoad: unknown }[] = [];
  const transfers = view.core.documentTransfersRef.current as Map<string, { abort: AbortController }>;
  (view.core.taskManagerListenersRef.current as Set<() => void>).add(() => {
    const tasks = view.core.documentTransferTasksRef.current as { id: string; archiveLoad?: { instanceId: number; operation: number; state: string } }[];
    for (const task of tasks) if (task.archiveLoad) {
      if (!seen.some(row => row.id === task.id && (row.archiveLoad as { state: string }).state === task.archiveLoad!.state)) seen.push({ id: task.id, archiveLoad: task.archiveLoad });
      if (task.archiveLoad.state === "running") transfers.get(task.id.slice("documentTransfer:".length))?.abort.abort();
    }
  });
  view.handle.copyAppDocumentArchive.mockImplementation(async (...args: unknown[]) => {
    const signal = args[2] as AbortSignal;
    const report = args[3] as (value: { operation: number; state: string; completed: number; total: number; ahead: number; fault: number[] }) => void;
    report({ operation: 23, state: "running", completed: 3, total: 9, ahead: 0, fault: [] });
    expect(signal.aborted).toBe(true);
    report({ operation: 23, state: "cancelled", completed: 3, total: 9, ahead: 0, fault: [] });
    throw signal.reason;
  });
  vi.spyOn(console, "warn").mockImplementation(() => undefined);
  await view.state.importDocumentArchive();
  expect(seen.map(row => row.archiveLoad)).toEqual(fixture.archiveTaskWitness);
  expect(new Set(seen.map(row => row.id)).size).toBe(1);
  expect(seen[0]?.id).toMatch(/^documentTransfer:/u);
  expect(view.calls).toContain("shell.documentTransfer.import-cancelled");
  expect(view.handle.destroyApp).toHaveBeenCalledWith(7);
  expect(view.core.documentTransferTasksRef.current).toEqual([]);
});

it("retires an unpublished ready archive when the task was cancelled", async () => {
  expect(new Ajv().validate(fixture.archiveTaskWitnessSchema, fixture.archiveReadyAfterCancelWitness)).toBe(true);
  const view = setup(), original = view.core.sessionRef.current;
  selection.files = [portableArchiveFile()];
  const seen: { instanceId: number; operation: number; state: string }[] = [];
  const transfers = view.core.documentTransfersRef.current as Map<string, { abort: AbortController }>;
  (view.core.taskManagerListenersRef.current as Set<() => void>).add(() => {
    const tasks = view.core.documentTransferTasksRef.current as { id: string; archiveLoad?: { instanceId: number; operation: number; state: string } }[];
    for (const task of tasks) if (task.archiveLoad && !seen.some(row => row.state === task.archiveLoad!.state)) {
      seen.push(task.archiveLoad);
      if (task.archiveLoad.state === "running") transfers.get(task.id.slice("documentTransfer:".length))?.abort.abort();
    }
  });
  view.handle.copyAppDocumentArchive.mockImplementation(async (...args: unknown[]) => {
    const signal = args[2] as AbortSignal;
    const report = args[3] as (value: { operation: number; state: string; completed: number; total: number; ahead: number; fault: number[] }) => void;
    report({ operation: 23, state: "running", completed: 3, total: 9, ahead: 0, fault: [] });
    expect(signal.aborted).toBe(true);
    report({ operation: 23, state: "ready", completed: 9, total: 9, ahead: 0, fault: [] });
  });
  vi.spyOn(console, "warn").mockImplementation(() => undefined);
  await view.state.importDocumentArchive();
  expect(seen).toEqual(fixture.archiveReadyAfterCancelWitness);
  expect(view.calls).toEqual(fixture.archiveReadyAfterCancelCleanup);
  expect(view.core.sessionRef.current).toBe(original);
  expect(view.core.adoptPreparedPrimarySession).not.toHaveBeenCalled();
  expect(view.core.documentTransferTasksRef.current).toEqual([]);
});

it("cancels an archive between file slices before creating a program", async () => {
  const view = setup(), chunkBytes = NATURAL_FILE_BROWSER_READ_CHUNK_BYTES_V1;
  const file = portableArchiveFile({ ...archive, parent_pack: new Uint8Array(chunkBytes + 1) });
  const slice = vi.spyOn(file, "slice");
  selection.files = [file];
  const progress: number[] = [];
  const transfers = view.core.documentTransfersRef.current as Map<string, { transfer: { progress: { completed: number } | null }; abort: AbortController }>;
  (view.core.taskManagerListenersRef.current as Set<() => void>).add(() => {
    for (const { transfer, abort } of transfers.values()) {
      const completed = transfer.progress?.completed;
      if (completed !== undefined && !abort.signal.aborted) {
        progress.push(completed);
        if (completed === chunkBytes) abort.abort();
      }
    }
  });
  vi.spyOn(console, "warn").mockImplementation(() => undefined);
  await view.state.importDocumentArchive();
  expect(progress).toEqual(Array.from({ length: chunkBytes / PAGED_BLOB_BYTES + 1 }, (_, i) => i * PAGED_BLOB_BYTES));
  expect(slice.mock.calls).toEqual([[0, 16], ...progress.slice(1).map(end => [16 + end - PAGED_BLOB_BYTES, 16 + end])]);
  expect(view.handle.createApp).not.toHaveBeenCalled();
  expect(view.calls).toContain("shell.documentTransfer.import-cancelled");
  expect(transfers.size).toBe(0);
});

it("refuses archives above the wire limit before slicing or creating a program", async () => {
  const view = setup();
  const header = new Uint8Array(16); header.set(new TextEncoder().encode("SEMIOAP1")); new DataView(header.buffer).setBigUint64(8, BigInt(DOCUMENT_ARCHIVE_MAXIMUM_BYTES + 1));
  const file = new File([header], "oversized.semio-archive");
  vi.spyOn(file, "size", "get").mockReturnValue(DOCUMENT_ARCHIVE_MAXIMUM_BYTES + 17);
  const slice = vi.spyOn(file, "slice");
  selection.files = [file];
  vi.spyOn(console, "warn").mockImplementation(() => undefined);
  await view.state.importDocumentArchive();
  expect(slice).toHaveBeenCalledExactlyOnceWith(0, 16);
  expect(view.handle.createApp).not.toHaveBeenCalled();
  expect(view.calls).toContain("shell.documentTransfer.import-unreadable");
  expect(view.core.documentTransfersRef.current.size).toBe(0);
});

it("awaits genuine native import acknowledgment before any persistence or opened notice", async () => {
  const view = setup(), imported = deferred<void>();
  view.handle.importAppMedia.mockImplementation(async () => { view.calls.push("import"); await imported.promise; });
  const pending = view.state.openNaturalFile();
  await vi.waitFor(() => expect(view.calls).toContain("import"));
  expect(view.core.writeLocalDocumentRef.current).not.toHaveBeenCalled();
  expect(view.calls).not.toContain("focus");
  expect(view.calls).not.toContain("shell.documentTransfer.file-opened");
  imported.resolve(); await pending;
  expect(view.calls).toContain("shell.documentTransfer.file-opened");
});

function setupSave(bound = true, segmented = false) {
  const view = setup(segmented);
  const entry = { documentId: document.documentId, clientInstanceId: "01900000-0000-4000-8000-000000000002", plugin: view.handle, session: view.target, persistenceBindings: [{ kind: "folder" }], persistence: { writable: true, posted: () => {} } };
  if (bound) view.core.openDocumentSessionsRef.current.set(document.documentId, entry);
  else {
    Object.assign(view.target, { documentInitialized: true });
    view.core.sessionRef.current = view.target;
    view.core.openDocumentRef.current.mockImplementation(async (..._args: unknown[]) => {
      view.calls.push("attach"); view.core.openDocumentSessionsRef.current.set(document.documentId, entry);
      return { runtimeKey: document.documentId, clientInstanceId: entry.clientInstanceId };
    });
  }
  const observer = () => view.core.localDocumentOwnersRef.current.get(entry.clientInstanceId) as { status: (persisted: boolean) => void; archive: (bytes: Uint8Array) => void };
  const requests = () => view.worker.postMessage.mock.calls.map(([message]) => decodeBackboneWorkerRequest((message as { wire: Uint8Array }).wire));
  return { ...view, entry, observer, requests };
}
it("browser Save shares automatic capture ordering when a newer edit arrives", async () => {
  browserStoreFlag.enabled = true;
  const view = setupSave(), entered = deferred<void>(), release = deferred<void>();
  let content = 1;
  const durable: number[] = [];
  const persistence = new FolderArchivePersistenceV1(async () => {
    const captured = content;
    if (captured === 1) { entered.resolve(); await release.promise; }
    durable.push(captured);
    const bytes = encodeDocumentArchiveBytes({ ...archive, parent_pack: [captured] });
    setTimeout(() => { Object.assign(view.entry, { heldArchive: bytes }); persistence.held(bytes); }, 0);
    return bytes;
  }, { now: () => 0, wait: async () => {} });
  view.handle.readAppDocumentArchive.mockImplementation(async () => ({ ...archive, parent_pack: new Uint8Array([content]) }));
  Object.assign(view.core, { localDataDir: "/@browser" });
  Object.assign(view.core.documents, { browserWriteGoneV1: () => false });
  Object.assign(view.entry, { persistenceBindings: [{ kind: "browser", dataClass: "persistedLocalOnly", key: "drawing-two", epoch: 2 }], persistence });
  Object.assign(view.target.app, { role: "editor" }); view.core.sessionRef.current = view.target;
  try {
    void persistence.published(false); await entered.promise;
    const saving = view.state.saveDocument();
    await new Promise<void>((resolve) => setTimeout(resolve, 0));
    const sent = view.requests().some((request) => request.kind === "send" && request.message.kind === "localDocumentArchive");
    content = 2; void persistence.published(); release.resolve();
    if (sent) { const task = [...view.core.documentTransfersRef.current.values()][0] as unknown as { abort: AbortController }; task.abort.abort(); await saving; }
    expect(sent).toBe(false);
    expect(await saving).toBe(document.documentId);
    expect(durable).toEqual([1, 2]);
    expect(view.calls).toContain("shell.documentTransfer.document-saved");
  } finally { release.resolve(); browserStoreFlag.enabled = false; }
});
it("native-file Save of a browser drawing uses its automatic writer before exporting", async () => {
  const view = setupSave(), done = deferred<void>();
  let owing = true;
  const persistence = { writable: true, stalled: false, get owing() { return owing; }, published: vi.fn(() => done.promise) };
  Object.assign(view.core.documents, { browserWriteGoneV1: () => false });
  Object.assign(view.entry, { persistenceBindings: [{ kind: "browser", dataClass: "persistedLocalOnly", key: "drawing-two", epoch: 2 }], persistence });
  view.core.sessionRef.current = view.target;
  const saving = view.state.saveNaturalFile();
  try {
    await new Promise<void>((resolve) => setTimeout(resolve, 0));
    const sent = view.requests().some((request) => request.kind === "send" && request.message.kind === "localDocumentArchive");
    if (sent) { const task = [...view.core.documentTransfersRef.current.values()][0] as unknown as { abort: AbortController }; task.abort.abort(); await saving; }
    expect(sent).toBe(false); expect(persistence.published).toHaveBeenCalledOnce();
    expect(selection.downloads).toEqual([]);
    Object.assign(view.entry, { heldArchive: encodeDocumentArchiveBytes(archive) }); owing = false; done.resolve();
    await saving; expect(selection.downloads).toHaveLength(1);
  } finally { done.resolve(); }
});
it("native-file Save retries if the browser writer held an older revision", async () => {
  const view = setupSave();
  let content = 1;
  const persistence = { writable: true, stalled: false, owing: false, published: vi.fn(async () => {
    const held = content;
    if (held === 1) content = 2;
    Object.assign(view.entry, { heldArchive: encodeDocumentArchiveBytes({ ...archive, parent_pack: [held] }) });
  }) };
  view.handle.readAppDocumentArchive.mockImplementation(async () => ({ ...archive, parent_pack: new Uint8Array([content]) }));
  Object.assign(view.core.documents, { browserWriteGoneV1: () => false });
  Object.assign(view.entry, { persistenceBindings: [{ kind: "browser", dataClass: "persistedLocalOnly", key: "drawing-two", epoch: 2 }], persistence });
  view.core.sessionRef.current = view.target;
  await view.state.saveNaturalFile();
  expect(persistence.published).toHaveBeenCalledTimes(2);
  expect(view.requests().some((request) => request.kind === "send" && request.message.kind === "localDocumentArchive")).toBe(false);
  expect(selection.downloads).toHaveLength(1);
});
it("retirement waits for a suspended browser writer before requesting settlement", async () => {
  const view = setupSave(), done = deferred<void>();
  let writable = false, owing = true;
  const persistence = { get awaiting() { return !writable; }, get writable() { return writable; }, stalled: false, get owing() { return owing; }, published: vi.fn(() => done.promise) };
  Object.assign(view.core.documents, { browserWriteGoneV1: () => false });
  Object.assign(view.entry, { persistenceBindings: [{ kind: "browser", dataClass: "persistedLocalOnly", key: "drawing-two", epoch: 2 }], persistence });
  view.core.sessionRef.current = view.target;
  const pending = view.core.persistProgramDocumentRef.current({ handle: view.handle, session: view.target, name: "Captured" }, new AbortController().signal);
  try {
    await new Promise<void>((resolve) => setTimeout(resolve, 0));
    expect(persistence.published).not.toHaveBeenCalled(); writable = true;
    await vi.waitFor(() => expect(persistence.published).toHaveBeenCalledOnce());
    Object.assign(view.entry, { heldArchive: encodeDocumentArchiveBytes(archive) }); owing = false; done.resolve();
    await pending;
    expect(view.requests().some((request) => request.kind === "send" && request.message.kind === "localDocumentArchive")).toBe(false);
  } finally { done.resolve(); }
});
it("browser retirement refuses an oversized archive without requesting a write", async () => {
  const view = setupSave(), published = vi.fn(async () => {});
  Object.assign(view.core.documents, { browserWriteGoneV1: () => false });
  Object.assign(view.entry, { persistenceBindings: [{ kind: "browser", dataClass: "persistedLocalOnly", key: "drawing-two", epoch: 2 }], persistence: { writable: true, awaiting: false, published } });
  view.core.sessionRef.current = view.target;
  view.handle.readAppDocumentArchive.mockResolvedValue({ ...archive, parent_spr: new Uint8Array(SAVED_DOCUMENT_MAXIMUM_BYTES_V1) });
  await expect(view.core.persistProgramDocumentRef.current({ handle: view.handle, session: view.target, name: "Full" }, new AbortController().signal)).rejects.toThrow("document-too-large");
  expect(published).not.toHaveBeenCalled();
});
it("browser Save can retry while the previous write failure remains visible", async () => {
  browserStoreFlag.enabled = true;
  const view = setupSave(), done = deferred<void>();
  let owing = true;
  const persistence = { writable: true, stalled: false, get owing() { return owing; }, published: vi.fn(() => done.promise) };
  Object.assign(view.core, { localDataDir: "/@browser" });
  Object.assign(view.core.documents, { browserWriteGoneV1: () => false });
  Object.assign(view.entry, { persistenceBindings: [{ kind: "browser", dataClass: "persistedLocalOnly", key: "drawing-two", epoch: 2 }], persistence, status: { writeFailure: { code: "browser-quota" } } });
  Object.assign(view.target.app, { role: "editor" }); view.core.sessionRef.current = view.target;
  try {
    const saving = view.state.saveDocument();
    await vi.waitFor(() => expect(persistence.published).toHaveBeenCalledOnce());
    await new Promise<void>((resolve) => setTimeout(resolve, 75));
    expect(view.calls).not.toContain("shell.documentTransfer.document-save-failed");
    Object.assign(view.entry, { heldArchive: encodeDocumentArchiveBytes(archive), status: {} }); owing = false; done.resolve();
    expect(await saving).toBe(document.documentId);
    expect(view.calls).toContain("shell.documentTransfer.document-saved");
  } finally { done.resolve(); browserStoreFlag.enabled = false; }
});
for (const outcome of ["saved", "superseded", "claim-lost", "failed"] as const) it(`browser Save waits for its own write: ${outcome}`, async () => {
  browserStoreFlag.enabled = true;
  const view = setupSave(), done = deferred<void>();
  let claimLost = false, owing = true;
  Object.assign(view.core, { localDataDir: "/@browser" });
  Object.assign(view.core.documents, { browserWriteGoneV1: () => claimLost });
  const persistence = { writable: true, stalled: false, get owing() { return owing; }, published: vi.fn(() => outcome === "failed" ? Promise.reject(new Error("write refused")) : done.promise) };
  Object.assign(view.entry, { persistenceBindings: [{ kind: "browser", dataClass: "persistedLocalOnly", key: "drawing-two", epoch: 2 }], persistence });
  Object.assign(view.target.app, { role: "editor" }); view.core.sessionRef.current = view.target;
  try {
    const saving = view.state.saveDocument();
    await vi.waitFor(() => expect(persistence.published).toHaveBeenCalledOnce());
    expect(view.calls).not.toContain("shell.documentTransfer.document-saved");
    if (outcome === "superseded") view.core.sessionRef.current = { ...view.target, instanceId: 99 };
    if (outcome === "claim-lost") claimLost = true;
    if (outcome === "saved") { Object.assign(view.entry, { heldArchive: encodeDocumentArchiveBytes(archive) }); owing = false; done.resolve(); }
    expect(await saving).toBe(outcome === "saved" ? document.documentId : null);
    expect(view.calls.includes("shell.documentTransfer.document-saved")).toBe(outcome === "saved");
  } finally { done.resolve(); browserStoreFlag.enabled = false; }
});
it("Save waits for exact fresh archive readback; persisted and older content do not permit download", async () => {
  const view = setupSave(), stale = deferred<Response>(), fresh = deferred<Response>();
  Object.assign(view.entry, { persistenceBindings: [{ kind: "folder", dataClass: "persistedLocalOnly", path: document.target }] });
  const fetchFolder = vi.spyOn(globalThis, "fetch").mockImplementationOnce(() => stale.promise).mockImplementationOnce(() => fresh.promise);
  const response = (bytes: Uint8Array) => ({ ok: true, status: 200, arrayBuffer: async () => Uint8Array.from(bytes).buffer }) as Response;
  const saving = view.state.saveNaturalFile();
  await vi.waitFor(() => expect(view.observer()).toBeDefined());
  expect(view.requests().filter(request => request.kind === "send").map(request => request.kind === "send" && request.message.kind)).toEqual(fixture.saveRequests);
  const count = view.requests().length;
  view.observer().status(false);
  expect(view.requests()).toHaveLength(count);
  expect(fetchFolder).not.toHaveBeenCalled();
  view.observer().status(true);
  await vi.waitFor(() => expect(fetchFolder).toHaveBeenCalledTimes(1));
  expect(fetchFolder.mock.calls[0]![0]).toBe(`/semio-backbone?uri=${encodeURIComponent(`folder://${document.target}`)}&documentId=${encodeURIComponent(document.documentId)}`);
  expect(view.requests()).toHaveLength(count);
  stale.resolve(response(encodeDocumentArchiveBytes({ ...archive, parent_pack: [9] })));
  await vi.waitFor(() => expect(fetchFolder).toHaveBeenCalledTimes(2));
  expect(view.handle.exportAppMedia).not.toHaveBeenCalled();
  expect(selection.downloads).toEqual([]);
  expect(view.calls).not.toContain("shell.documentTransfer.file-saved");
  expect(view.requests()).toHaveLength(count);
  fresh.resolve(response(encodeDocumentArchiveBytes(archive)));
  await saving;
  expect(selection.downloads).toHaveLength(1);
  expect(view.calls.slice(-2)).toEqual(fixture.savePublished);
  expect(view.core.localDocumentOwnersRef.current.size).toBe(0);
  expect(view.core.documentTransfersRef.current.size).toBe(0);
  expect(view.requests()).toHaveLength(count);
});
it("Save exports a document too large to open again without writing it over its last saved state", async () => {
  const view = setupSave();
  view.handle.readAppDocumentArchive.mockResolvedValue({ ...archive, parent_spr: new Uint8Array(SAVED_DOCUMENT_MAXIMUM_BYTES_V1) });
  await view.state.saveNaturalFile();
  expect(view.requests()).toEqual([]); expect(selection.downloads).toHaveLength(1);
});
for (const bound of [true, false]) it("retirement refuses a document too large to open again, attached: " + bound, async () => {
  const view = setupSave(bound); view.core.sessionRef.current = view.target;
  view.core.localCatalogRef.current.documents = [document];
  view.handle.readAppDocumentArchive.mockResolvedValue({ ...archive, parent_spr: new Uint8Array(SAVED_DOCUMENT_MAXIMUM_BYTES_V1) });
  await expect(view.core.persistProgramDocumentRef.current({ handle: view.handle, session: view.target, name: "Full.txt" }, new AbortController().signal)).rejects.toThrow("document-too-large");
  expect(view.requests()).toEqual([]); expect(view.core.writeLocalDocumentRef.current).not.toHaveBeenCalled();
});
it("Save refuses unfinished history and resumes from the completed document", async () => {
  const view = setupSave();
  const owner = programHistoryKeyV1(view.target);
  const otherOwner = programHistoryKeyV1({ ...view.target, instanceId: 8 });
  const editing = { timeTravel: { stage: "finalizing" } };
  const history = vi.spyOn(view.core.historyStore, "get").mockReturnValue({ [owner]: editing, [otherOwner]: editing });
  await view.state.saveNaturalFile();
  expect(view.calls).toEqual(["shell.documentTransfer.file-save-history-active"]);
  expect(view.handle.readAppDocumentArchive).not.toHaveBeenCalled();
  expect(view.core.documentTransfersRef.current.size).toBe(0);
  expect(selection.downloads).toEqual([]);

  history.mockReturnValue({ [otherOwner]: editing });
  const saving = view.state.saveNaturalFile();
  await vi.waitFor(() => expect(view.observer()).toBeDefined());
  view.observer().archive(encodeDocumentArchiveBytes(archive));
  await saving;
  expect(selection.downloads).toHaveLength(1);
  expect(view.calls).toContain("shell.documentTransfer.file-saved");
});
for (const invalidated of ["sealed", "history"] as const) it(`Save refuses delivery after ${invalidated} invalidates the admitted instance`, async () => {
  const view = setupSave(), exported = deferred<Awaited<ReturnType<typeof view.handle.exportAppMedia>>>();
  const artifact = await view.handle.exportAppMedia();
  view.handle.exportAppMedia.mockClear();
  view.handle.exportAppMedia.mockImplementation(async () => exported.promise);
  const saving = view.state.saveNaturalFile();
  await vi.waitFor(() => expect(view.observer()).toBeDefined());
  view.observer().archive(encodeDocumentArchiveBytes(archive));
  await vi.waitFor(() => expect(view.handle.exportAppMedia).toHaveBeenCalledTimes(1));
  if (invalidated === "sealed") view.core.sealedInstancesRef.current.sealed.mockReturnValue(true);
  else vi.spyOn(view.core.historyStore, "get").mockReturnValue({ [programHistoryKeyV1(view.target)]: { timeTravel: { stage: "editing" } } });
  exported.resolve(artifact);
  await saving;
  expect(view.core.openDocumentSessionsRef.current.size).toBe(1);
  expect(selection.downloads).toEqual([]);
  expect(view.calls).toContain(invalidated === "sealed" ? "shell.documentTransfer.file-save-cancelled" : "shell.documentTransfer.file-save-history-active");
  expect(view.calls).not.toContain("shell.documentTransfer.file-saved");
});
for (const failure of ["cancel", "stale", "archive"] as const) it("Save refuses download after " + failure, async () => {
  const view = setupSave();
  if (failure === "archive") view.handle.readAppDocumentArchive.mockRejectedValue(Error("disk unavailable"));
  const saving = view.state.saveNaturalFile();
  if (failure !== "archive") {
    await vi.waitFor(() => expect(view.observer()).toBeDefined());
    if (failure === "cancel") {
      const task = [...view.core.documentTransfersRef.current.values()][0] as { abort: AbortController };
      task.abort.abort();
    } else { const observer = view.observer(); view.core.openDocumentSessionsRef.current.clear(); observer.archive(encodeDocumentArchiveBytes(archive)); }
  }
  await saving;
  expect(selection.downloads).toEqual([]);
  expect(view.calls).not.toContain("shell.documentTransfer.file-saved");
  expect(view.core.documentTransferFlightRef.current).toBe(false);
  expect(view.core.localDocumentOwnersRef.current.size).toBe(0);
});
it("Save shows the selected app declared typed refusal without downloading", async () => {
  const view = setupSave();
  Object.assign(view.target.app, { faultNotices: [{ code: "sample.save.loss", label: { native: { en: "Lost {item}", de: "Verloren {item}" }, reuse: { en: "Lost {item}", de: "Verloren {item}" } } }] });
  view.handle.exportAppMedia.mockRejectedValue(new SemioFaultError({ origin: "plugin", code: "sample.save.loss", severity: "error", message: "detail", scope: {}, retryable: false, params: { item: "weather" } }));
  const saving = view.state.saveNaturalFile();
  await vi.waitFor(() => expect(view.observer()).toBeDefined());
  view.observer().archive(encodeDocumentArchiveBytes(archive));
  await saving;
  expect(selection.downloads).toEqual([]);
  expect(view.calls).toContain("sample.save.loss");
  const notice = view.core.showTransientNoticeRef.current.mock.calls.find(([, , code]) => code === "sample.save.loss");
  expect(["Lost weather", "Verloren weather"]).toContain(notice?.[0]);
  expect(view.calls).not.toContain("shell.documentTransfer.file-save-failed");
  expect(view.calls).not.toContain("shell.documentTransfer.file-saved");
  expect(view.core.documentTransferFlightRef.current).toBe(false);
});
it("Save persists and attaches a palette draft before catalog acknowledgment and export", async () => {
  const view = setupSave(false), ack = deferred<{ documents: typeof document[] }>();
  view.core.recordLocalCatalogRef.current.mockImplementation(async () => { view.calls.push("catalog"); return ack.promise; });
  const saving = view.state.saveNaturalFile();
  await vi.waitFor(() => expect(view.calls).toContain("catalog"));
  expect(view.calls.filter(call => ["write", "attach", "catalog", "export"].includes(call))).toEqual(fixture.saveDraftBeforeAck);
  expect(selection.downloads).toEqual([]);
  ack.resolve({ documents: [document] });
  await vi.waitFor(() => expect(view.observer()).toBeDefined());
  expect(view.handle.exportAppMedia).not.toHaveBeenCalled();
  view.observer().archive(encodeDocumentArchiveBytes(archive));
  await saving;
  expect(view.calls).toContain("export");
  expect(view.calls).toContain("shell.documentTransfer.file-saved");
});
it("Save refuses an owner retired during native export", async () => {
  const view = setupSave(), exported = deferred<Awaited<ReturnType<typeof view.handle.exportAppMedia>>>();
  const artifact = await view.handle.exportAppMedia();
  view.handle.exportAppMedia.mockClear();
  view.handle.exportAppMedia.mockImplementation(async () => exported.promise);
  const saving = view.state.saveNaturalFile();
  await vi.waitFor(() => expect(view.observer()).toBeDefined());
  view.observer().archive(encodeDocumentArchiveBytes(archive));
  await vi.waitFor(() => expect(view.handle.exportAppMedia).toHaveBeenCalledTimes(1));
  view.core.openDocumentSessionsRef.current.clear();
  exported.resolve(artifact);
  await saving;
  expect(selection.downloads).toEqual([]);
  expect(view.calls).not.toContain("shell.documentTransfer.file-saved");
});

it("Save retries natural bytes exported after the proved document was edited", async () => {
  const view = setupSave(), exported = deferred<Awaited<ReturnType<typeof view.handle.exportAppMedia>>>();
  const artifact = await view.handle.exportAppMedia();
  view.handle.exportAppMedia.mockClear(); view.calls.length = 0;
  view.handle.exportAppMedia.mockImplementation(async () => exported.promise);
  const saving = view.state.saveNaturalFile();
  await vi.waitFor(() => expect(view.observer()).toBeDefined());
  const first = view.observer();
  first.archive(encodeDocumentArchiveBytes(archive));
  await vi.waitFor(() => expect(view.handle.exportAppMedia).toHaveBeenCalledTimes(1));
  const changed = { ...archive, parent_pack: new Uint8Array([9]) };
  view.handle.readAppDocumentArchive.mockResolvedValue(changed);
  exported.resolve({ ...artifact, data: new Uint8Array([66]) });
  await vi.waitFor(() => { expect(view.observer()).toBeDefined(); expect(view.observer()).not.toBe(first); });
  expect(selection.downloads).toEqual([]);
  view.observer().archive(encodeDocumentArchiveBytes(changed));
  await saving;
  expect(view.handle.exportAppMedia).toHaveBeenCalledTimes(2);
  expect(selection.downloads).toHaveLength(1);
  expect(view.calls).toContain("shell.documentTransfer.file-saved");
});

for (const retired of ["plugin", "worker"] as const) it("Save refuses " + retired + " replacement during final archive read", async () => {
  const view = setupSave(), finalRead = deferred<typeof archive>();
  let reads = 0;
  view.handle.readAppDocumentArchive.mockImplementation(async () => ++reads === 1 ? archive : finalRead.promise);
  const saving = view.state.saveNaturalFile();
  await vi.waitFor(() => expect(view.observer()).toBeDefined());
  view.observer().archive(encodeDocumentArchiveBytes(archive));
  await vi.waitFor(() => expect(reads).toBe(2));
  if (retired === "plugin") view.core.loadedPluginsRef.current = [];
  else view.core.backboneWorkerRef.current = { postMessage: vi.fn() };
  finalRead.resolve(archive);
  await saving;
  expect(selection.downloads).toEqual([]);
  expect(view.calls).not.toContain("shell.documentTransfer.file-saved");
});

it("retirement persists the captured unbound draft without focusing or exporting", async () => {
  const view = setupSave(false); view.core.resolveSyncTargetSession = () => ({ ...view.target, instanceId: 99 });
  await view.core.persistProgramDocumentRef.current({ handle: view.handle, session: view.target, name: "Captured.txt" }, new AbortController().signal);
  expect(view.core.writeLocalDocumentRef.current).toHaveBeenCalledTimes(1);
  expect(view.core.openDocumentRef.current).toHaveBeenCalledTimes(1);
  expect(view.core.recordLocalCatalogRef.current).toHaveBeenCalledTimes(1);
  expect(view.handle.exportAppMedia).not.toHaveBeenCalled(); expect(selection.downloads).toEqual([]); expect(view.calls).not.toContain("focus");
});
const historyOf = (session: object, entries: readonly object[]) => () => ({ [programHistoryKeyV1(session as never)]: { ...EMPTY_SHELL_HISTORY_PROJECTION_V1, entries: Object.fromEntries(entries.map((entry, seq) => [String(seq), { seq, ...entry }])) } });
for (const [name, entries, stored] of [
  ["an example nobody changed", [], 0],
  ["an edit that was undone", [{ kind: "mutation", applied: false }], 0],
  ["an edit", [{ kind: "mutation" }], 1],
  ["an edit followed by a checkpoint", [{ kind: "mutation" }, { kind: "history", actionId: "commitCheckpoint" }], 1],
] as const) it("retirement keeps an unkept document only when the person changed it: " + name, async () => {
  const view = setupSave(false);
  Object.assign(view.target, { documentInitialized: false });
  view.core.historyStore.get = historyOf(view.target, entries);
  await view.core.persistProgramDocumentRef.current({ handle: view.handle, session: view.target, name: "Draft.txt" }, new AbortController().signal);
  expect(view.core.writeLocalDocumentRef.current).toHaveBeenCalledTimes(stored);
});
it("retirement accepts an authoritative documentless identity without creating storage", async () => {
  const view = setupSave(false); view.handle.readAppDocumentIdentity.mockResolvedValue({ parent_document_id: null } as never);
  await view.core.persistProgramDocumentRef.current({ handle: view.handle, session: view.target, name: "Tool" }, new AbortController().signal);
  expect(view.core.writeLocalDocumentRef.current).not.toHaveBeenCalled(); expect(view.handle.readAppDocumentArchive).not.toHaveBeenCalled();
});
it("retirement refuses identity failure rather than treating it as a documentless tool", async () => {
  const view = setupSave(false); view.handle.readAppDocumentIdentity.mockRejectedValue(Error("channel unavailable"));
  await expect(view.core.persistProgramDocumentRef.current({ handle: view.handle, session: view.target, name: "Draft" }, new AbortController().signal)).rejects.toThrow("channel unavailable");
  expect(view.core.writeLocalDocumentRef.current).not.toHaveBeenCalled(); expect(view.core.documentTransferFlightRef.current).toBe(false);
});
it("retirement of an attached owner waits for the exact captured archive on disk", async () => {
  const view = setupSave(); view.core.sessionRef.current = view.target;
  const pending = view.core.persistProgramDocumentRef.current({ handle: view.handle, session: view.target, name: "Captured.txt" }, new AbortController().signal);
  await vi.waitFor(() => expect(view.observer()).toBeDefined());
  view.observer().status(true); view.observer().archive(encodeDocumentArchiveBytes({ ...archive, parent_pack: [8] }));
  expect(view.core.documentTransferFlightRef.current).toBe(true);
  view.observer().archive(encodeDocumentArchiveBytes(archive)); await pending;
  expect(view.core.documentTransferFlightRef.current).toBe(false); expect(view.handle.exportAppMedia).not.toHaveBeenCalled(); expect(selection.downloads).toEqual([]);
});
it("new natural opening refuses a plugin already being retired", async () => {
  const view = setup(); view.core.pluginOpInFlightRef.current.add(view.handle.pluginId);
  await view.state.openNaturalFile(); expect(view.handle.createApp).not.toHaveBeenCalled(); expect(view.calls).not.toContain("focus");
});

it("retirement recovers an existing kept owner with current bytes before reattaching, and settles the reattachment before the instance may close", async () => {
  const view = setupSave(false); view.core.localCatalogRef.current.documents = [document];
  const currentArchive = { ...archive, parent_pack: [9], members: [{ ordinal: 0, reference: { artifact_id: "child", artifact_kind: "stdio.txt", standard: "utf-8", subset: "*" }, owner: { parent: { artifact_id: document.documentId, artifact_kind: "stdio.txt", standard: "utf-8", subset: "*" }, slot: "member", child_id: "child" }, envelope_pack: [7] }] };
  view.handle.readAppDocumentArchive.mockResolvedValue(currentArchive as never);
  await view.core.persistProgramDocumentRef.current({ handle: view.handle, session: view.target, name: "Recovered.txt" }, new AbortController().signal);
  const admission = view.core.writeLocalDocumentRef.current.mock.calls[0]![0] as { document: typeof document; archive: Uint8Array };
  expect(admission.document).toEqual(document); expect(admission.archive).toEqual(encodeDocumentArchiveBytes(currentArchive));
  expect(view.calls.filter(call => ["drain", "write", "attach", "catalog", "focus"].includes(call))).toEqual(["drain", "write", "attach", "drain"]);
  expect(view.handle.loadAppDocumentArchive).not.toHaveBeenCalled(); expect(selection.downloads).toEqual([]);
});
it("recovery refuses attachment if native content changes after the verified write", async () => {
  const view = setupSave(false); view.core.localCatalogRef.current.documents = [document];
  view.core.writeLocalDocumentRef.current.mockImplementation(async () => { view.handle.readAppDocumentArchive.mockResolvedValue({ ...archive, parent_pack: new Uint8Array([9]) }); return true; });
  await expect(view.core.persistProgramDocumentRef.current({ handle: view.handle, session: view.target, name: "Recovered.txt" }, new AbortController().signal)).rejects.toThrow("saved-revision-changed");
  expect(view.core.openDocumentRef.current).not.toHaveBeenCalled();
});

it("recovery refuses a kept record retired during its archive write", async () => {
  const view = setupSave(false); view.core.localCatalogRef.current.documents = [document];
  view.core.writeLocalDocumentRef.current.mockImplementation(async () => { view.core.localCatalogRef.current.documents = []; return true; });
  await expect(view.core.persistProgramDocumentRef.current({ handle: view.handle, session: view.target, name: "Recovered.txt" }, new AbortController().signal)).rejects.toThrow("persistence-owner-unavailable");
  expect(view.core.openDocumentRef.current).not.toHaveBeenCalled();
});

for (const outcome of fixture.segmentedSave) it("Save delivers staged native output " + outcome.id, async () => {
  const view = setupSave(true, true);
  const portId = "artifact:native", mediaType = "application/pdf", formatKind = "s.stdio.pdf@1.7";
  const identity = { app_instance_id: view.target.instanceId, parent_document_id: document.documentId, base_revision: 3n };
  const handle = { ...identity, operation_id: 8n, generation: 2n };
  let segments: Uint8Array[] = [];
  const submitted = vi.fn(async () => { segments = outcome.chunks.map(bytes => Uint8Array.from(bytes)); return handle; });
  Object.assign(view.handle, {
    readAppDocumentIdentity: async () => identity,
    submitMediaExport: submitted,
    pollMediaExport: async () => ({ handle, state: "complete", applied_progress: 2n, checkpoint_available: false, mime_type: mediaType, total_bytes: BigInt(segments.reduce((total, bytes) => total + bytes.length, 0)), detail: "", descriptor: [...encodePackValue({ portId, kindId: formatKind, mediaType: { class: "data", form: "document" }, wire: { kind: "binary", format_kind: formatKind } })] }),
    takeMediaExportChunk: async () => {
      const data = segments.shift();
      if (data !== undefined) return { handle, data, terminal: false };
      if (outcome.id === "edited" && submitted.mock.calls.length === 1) view.handle.readAppDocumentArchive.mockResolvedValue({ ...archive, parent_pack: new Uint8Array([9]) });
      return { handle, data: new Uint8Array(), terminal: true };
    },
    cancelMediaExport: vi.fn(),
  });
  const saving = view.state.saveNaturalFile();
  await vi.waitFor(() => expect(view.observer()).toBeDefined());
  expect(submitted).not.toHaveBeenCalled();
  const first = view.observer();
  first.archive(encodeDocumentArchiveBytes(archive));
  if (outcome.id === "edited") {
    await vi.waitFor(() => { expect(view.observer()).toBeDefined(); expect(view.observer()).not.toBe(first); });
    expect(selection.aborted).toBe(true);
    expect(selection.downloads).toEqual([]);
    view.observer().archive(encodeDocumentArchiveBytes({ ...archive, parent_pack: new Uint8Array([9]) }));
  }
  await saving;
  expect(view.core.treeWindowSchedulerRef.current.deferResourceContinuations).toHaveBeenCalledTimes(outcome.id === "edited" ? 2 : 1);
  expect(view.core.treeWindowSchedulerRef.current.deferResourceContinuations.mock.results[0]!.value).toHaveBeenCalledOnce();
  expect(submitted).toHaveBeenCalledTimes(outcome.id === "edited" ? 2 : 1);
  expect(submitted).toHaveBeenCalledWith(view.target.instanceId, portId, document.documentId, identity.base_revision, 0);
  expect(view.handle.exportAppMedia).not.toHaveBeenCalled();
  expect(selection.segmented).toEqual(outcome.id === "edited" ? [...outcome.chunks, ...outcome.chunks] : outcome.chunks);
  expect(selection.downloads).toHaveLength(outcome.delivered ? 1 : 0);
  expect(selection.aborted).toBe(outcome.id === "edited" || !outcome.delivered);
  expect(view.calls.includes("shell.documentTransfer.file-saved")).toBe(outcome.delivered);
});
it("opens a dropped OS file through the same path as Open without asking the picker", async () => {
  const view = setup();
  selection.files = [];
  await view.state.openNaturalFile(new File(["hi"], "Dropped.txt"));
  expect(view.calls.filter(call => ["create", "import", "write", "attach", "catalog", "focus"].includes(call))).toEqual(["create", "import", "write", "attach", "catalog", "focus"]);
  expect((view.core.writeLocalDocumentRef.current.mock.calls[0]![0] as unknown as { document: typeof document }).document.name).toBe("Dropped.txt");
  expect(view.calls).toContain("shell.documentTransfer.file-opened");
  expect(view.core.documentTransferFlightRef.current).toBe(false);
});
it("Save keeps the file name the document was opened from", async () => {
  const view = setupSave();
  view.core.localCatalogRef.current.documents = [{ ...document, name: "Budget 2026.TXT" }];
  const saving = view.state.saveNaturalFile();
  await vi.waitFor(() => expect(view.observer()).toBeDefined());
  view.observer().archive(encodeDocumentArchiveBytes(archive));
  await saving;
  expect(selection.downloads).toEqual(["Budget 2026.TXT"]);
});
it("Save names a document that never came from a file by kind and time", async () => {
  const view = setupSave();
  const saving = view.state.saveNaturalFile();
  await vi.waitFor(() => expect(view.observer()).toBeDefined());
  view.observer().archive(encodeDocumentArchiveBytes(archive));
  await saving;
  expect(selection.downloads).toHaveLength(1);
  expect(selection.downloads[0]).toMatch(/^txt-\d{8}T\d{6}Z\.txt$/u);
});

const standaloneOpening = opened.cases.find(entry => entry.id === "standalone-adopts-the-opened-file")!;
it("keeps the active dirty drawing when its replacement is cancelled before adoption", async () => {
  browserStoreFlag.enabled = true;
  const view = setup(false, false), proceed = deferred<void>(), entered = deferred<void>(), finished = deferred<void>();
  const previous = view.core.sessionRef.current;
  const dirty = { cursor: 1, entries: { edit: { seq: 1, kind: "mutation", applied: true } } }, key = `${previous.pluginId}#${previous.instanceId}`;
  view.core.historyStore.get = () => ({ [key]: dirty });
  const keep = vi.fn(async (_handle: unknown, _app: unknown, _instance: number, _name: string, _signal: AbortSignal, _source: unknown, publish: () => Promise<boolean>) => {
    entered.resolve(); await proceed.promise; await publish(); finished.resolve();
  });
  Object.assign(view.core, { localDataDir: "/@browser", sessionWorkRef: { current: { pending: () => 0 } } });
  Object.assign(view.core.scope, { rootRef: {} });
  Object.assign(view.core.documents, { keepImportedProgramV1: keep, storeShownV1: vi.fn(async () => {}) });
  try {
    const pending = view.state.openNaturalFile(); await entered.promise;
    const task = [...view.core.documentTransfersRef.current.values()][0] as unknown as { abort: AbortController };
    task.abort.abort();
    expect(view.handle.destroyApp).not.toHaveBeenCalled();
    expect(view.core.sessionRef.current).toBe(previous);
    expect(view.core.historyStore.get()[key]).toBe(dirty);
    expect(view.core.adoptPreparedPrimarySession).not.toHaveBeenCalled();
    proceed.resolve(); await finished.promise; await pending;
    expect(view.handle.destroyApp).toHaveBeenCalledExactlyOnceWith(7);
    expect(view.core.sessionRef.current).toBe(previous);
    expect(view.core.adoptPreparedPrimarySession).not.toHaveBeenCalled();
  } finally { proceed.resolve(); browserStoreFlag.enabled = false; }
});

it("keeps a published import and offers the real retry notice when attachment fails after cancellation", async () => {
  browserStoreFlag.enabled = true;
  const view = setup(false, false), proceed = deferred<void>(), attaching = deferred<void>(), fail = deferred<void>();
  const previous = view.core.sessionRef.current;
  let attempts = 0;
  const keep = vi.fn(async (_handle: unknown, _app: unknown, _instance: number, _name: string, _signal: AbortSignal, _source: unknown, publish: () => Promise<boolean>) => {
    attempts++;
    if (attempts === 1) { await proceed.promise; expect(await publish()).toBe(true); attaching.resolve(); await fail.promise; throw new Error("attachment refused"); }
    await publish();
  });
  Object.assign(view.core, { localDataDir: "/@browser", sessionWorkRef: { current: { pending: () => 0 } } });
  Object.assign(view.core.scope, { rootRef: {} });
  Object.assign(view.core.documents, { keepImportedProgramV1: keep, storeShownV1: vi.fn(async () => {}) });
  try {
    const pending = view.state.openNaturalFile();
    await vi.waitFor(() => expect(keep, JSON.stringify(view.calls)).toHaveBeenCalledOnce());
    expect(view.core.sessionRef.current).toBe(previous);
    proceed.resolve(); await attaching.promise;
    expect(view.core.sessionRef.current.instanceId).toBe(7);
    const task = [...view.core.documentTransfersRef.current.values()][0] as unknown as { abort: AbortController };
    task.abort.abort(); fail.resolve(); await pending;
    expect(view.handle.destroyApp).not.toHaveBeenCalled();
    expect(view.core.sessionRef.current.instanceId).toBe(7);
    const notice = view.core.showTransientNoticeRef.current.mock.calls.find((args) => args[2] === "shell.documentTransfer.import-original-not-kept") as unknown as [string, string, string, { label: string; available(): boolean; run(): void }] | undefined;
    expect(notice?.[1]).toBe("warning"); expect(notice?.[3].label).toBeTruthy(); expect(notice?.[3].available()).toBe(true);
    const alert = render(<TransientNotice notice={{ id: 1, message: notice![0], kind: "warning", code: notice![2], action: notice![3] }} closeLabel="Close" onClose={() => {}} />);
    expect(alert.getByRole("alert").textContent).toContain(notice![0]);
    fireEvent.click(alert.getByRole("button", { name: notice![3].label }));
    await vi.waitFor(() => expect(attempts).toBe(2)); alert.unmount();
    view.core.sessionRef.current = previous;
    expect(notice![3].available()).toBe(false);
    view.core.sessionRef.current = { ...previous, instanceId: previous.instanceId + 1 };
    expect(notice![3].available()).toBe(false);
  } finally { browserStoreFlag.enabled = false; }
});

it("a standalone program host adopts the opened file as its program after it is durable, so every window follows it", async () => {
  const view = setup(false, false);
  view.core.sessionRef.current = { ...view.core.sessionRef.current, pluginId: view.handle.pluginId, app: { id: document.surface.appId } };
  await view.state.openNaturalFile();
  expect(view.calls.filter(call => ["import", "write", "attach", "catalog", "focus", "adopt"].includes(call))).toEqual(["import", "write", "attach", "catalog", standaloneOpening.publication === "adopt-primary" ? "adopt" : "focus"]);
  expect(view.core.adoptPreparedPrimarySession).toHaveBeenCalledWith(document.surface.appId, expect.objectContaining({ handle: view.handle, instanceId: 7 }));
  expect(view.core.sessionRef.current.instanceId).toBe(7);
  expect(view.calls).toContain("shell.documentTransfer.file-opened");
  expect(view.core.dispatch).toHaveBeenCalledWith({ type: "SET_ACTIVE_EXAMPLE_ID", value: "" });
  expect(view.handle.destroyApp).not.toHaveBeenCalled();
});
it("a standalone program host whose session switch refuses the opened file retires it and unlists it", async () => {
  const view = setup(false, false);
  view.core.adoptPreparedPrimarySession.mockImplementation(async () => { view.calls.push("adopt"); });
  vi.spyOn(console, "warn").mockImplementation(() => undefined);
  await view.state.openNaturalFile();
  expect(view.calls).toContain("adopt");
  expect(view.calls).toContain("close");
  expect(view.handle.destroyApp).toHaveBeenCalledWith(7);
  expect(view.calls).not.toContain("shell.documentTransfer.file-opened");
  expect(view.core.documentTransferFlightRef.current).toBe(false);
});
it("a standalone program host reopens a kept file as its program, and a kept file it already shows needs no switch", async () => {
  const view = setup(false, false); view.core.localCatalogRef.current.documents = [document];
  await view.state.openKeptFile(document, new AbortController().signal);
  expect(view.calls.filter(call => ["load", "attach", "focus", "adopt"].includes(call))).toEqual(["load", "attach", "adopt"]);
  expect(view.core.sessionRef.current.instanceId).toBe(7);
  view.core.openDocumentSessionsRef.current.set(document.documentId, { plugin: view.handle, session: { app: view.core.loadedPluginsRef.current[0]!.manifest.apps[0], instanceId: 7 }, persistence: { writable: true } });
  view.core.adoptPreparedPrimarySession.mockClear(); view.core.readLocalDocumentRef.current.mockClear();
  await view.state.openKeptFile(document, new AbortController().signal);
  expect(view.core.adoptPreparedPrimarySession).not.toHaveBeenCalled(); expect(view.core.readLocalDocumentRef.current).not.toHaveBeenCalled();
  expect(view.calls.filter(call => call === "shell.documentTransfer.file-opened")).toHaveLength(2);
});
it("a standalone program host checkpoints the uncommitted edits of the program it replaces before the switch retires it", async () => {
  const view = setup(false, false);
  const primary = { ...view.core.sessionRef.current, pluginId: view.handle.pluginId, app: { id: document.surface.appId, controllerId: "pdf" }, instanceId: 1 };
  view.core.sessionRef.current = primary;
  view.core.historyStore.get = () => ({ [`${primary.pluginId}#1`]: { cursor: 2, entries: { a: { seq: 1, kind: "mutation", applied: true }, b: { seq: 2, kind: "mutation", applied: true } } } });
  await view.state.openNaturalFile();
  expect(view.calls.filter(call => ["catalog", "commitCheckpoint", "adopt"].includes(call))).toEqual(["catalog", "commitCheckpoint", "adopt"]);
  expect(view.core.onAction).toHaveBeenCalledWith(expect.objectContaining({ controllerId: "pdf", action: "commitCheckpoint" }));
  expect(view.core.sessionRef.current.instanceId).toBe(7);
});
it("asks which editor opens a file that several can, opens with the chosen one and opens nothing when the question is dismissed", async () => {
  for (const choice of ["other", null]) {
    const view = setup(), app = view.core.loadedPluginsRef.current[0]!.manifest.apps[0]!;
    const named = { ...app, label: "Native", dialect: { artifactKind: "txt", standard: "1", subset: "*" } };
    const other = { ...named, id: "other", label: "Other", dialect: { artifactKind: "s.test.model", standard: "1", subset: "*" } };
    view.core.loadedPluginsRef.current[0]!.manifest = { label: "Plugin", apps: [{ ...named, role: "editor" }, { ...other, role: "editor" }] } as never;
    const request = vi.fn(async (_question: { options: readonly { id: string }[] }) => choice === null ? null : view.handle.pluginId + "\u0000" + choice);
    Object.assign(view.core, { openWithPrompts: { request } });
    await view.state.openNaturalFile();
    expect(request.mock.calls[0]![0].options.map(option => option.id.split("\u0000")[1])).toEqual(["other", app.id]);
    expect(view.handle.importAppMedia).toHaveBeenCalledTimes(choice === null ? 0 : 1);
    if (choice === null) expect(view.handle.createApp).not.toHaveBeenCalled();
  }
});
