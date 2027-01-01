import { createDocumentPictureTrackerV1 } from "../🖼️thumbnail/🌐️browser/🟦️.ts";
import { useBeforeUnloadGuardV1 } from "../../🏛️ShellHost/🚪️close-guard/🟦️.tsx";
import { documentActivityForRootV1 } from "../🧭️session/🪟️activity/🟦️.ts";
import { FrozenDocumentV1 } from "../🧊️frozen/🟦️.tsx";
import { SharedBorderRow, sharedBorderlessBoxProps } from "@semio-tech/ui-react";
import * as React from "../../⚛️react-port/🟦️.ts";
import { StoredRecoveryScopeV1, useStoredBackupNoticeV1 } from "./💾️backup-notice/🟦️.tsx";
import { takeOverSelectedDocumentV1 } from "./🤝️takeover/🟦️.ts";
import type { ArtifactSyncStatus, PersistenceBinding } from "@semio-tech/framework/backbone";
import { deriveSavedStateV1 } from "../../🛠️ShellHelpers/💾️saved-state/🟦️.ts";
import { observeBrowserDocumentNameV1 } from "../📛️name/🟦️.ts";
import { createBrowserDocumentWritersV1 } from "../🗄️browser-documents/🟦️.ts";
import { parseSurfaceAppId, type AppDefinition } from "@semio-tech/framework";
import { decodeDocumentArchiveBytes, encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import type { PluginWasmHandle } from "../../🔌️PluginRuntime/🟦️.tsx";
import { saveBrowserFileV1, savePreparedBrowserFileV1 } from "../../../../../🏪️store/🌐️browser-store/📄️files/🟦️.ts";
import { BROWSER_STORE_POLICY_V1, BrowserStoreErrorV1, browserStoreTextV1, createBrowserStoreV1, holdUpdateUntil, persistOnFirstSaveV1, type BrowserPersistenceV1, type BrowserRecoverySelectionV1, type BrowserStoreV1 } from "../../../../../🏪️store/🌐️browser-store/🟦️.ts";
import { openIndexedRecordStoreV1 } from "../../../../../🏪️store/🌐️browser-store/🗄️indexed-db/🟦️.ts";
import { BROWSER_DOCUMENT_FILE_V1, browserLibraryV1, documentFileV1, linkedBrowserDocumentKeyV1, storedDocumentFileV1, type BrowserBlobsV1, type BrowserLibraryV1 } from "../../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts";
import { browserBlobStore } from "../../../../../🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import { DocumentLibraryV1, documentLibraryFilesV1, documentLibraryTextV1, type DocumentLibraryCommandV1 } from "../🟦️.tsx";
import { createBrowserTabV1, type BrowserTabV1 } from "../../../../../🏪️store/🌐️browser-store/🤝️handover/🟦️.ts";
import { leaveDocumentV1, replaceUnattachedV1, storeShownAgainV1, switchShownV1, settlePreviousDocumentV1 } from "../🧳️previous/🟦️.ts";
import { documentChangeCountV1 } from "../../🏛️ShellHost/🗃️browser-documents/🟦️.ts";
import { readEmbeddedSiteV1, siteDocumentExampleV1 } from "../../../../../🧑‍💻dev/🌐️site/🟦️.ts";
import { freeDocumentNameV1 } from "../../🏛️ShellHost/🗂️local-documents/🟦️.ts";
import { storeHeldDocumentV1, storeImportedDocumentV1 } from "../📥️imported/🟦️.ts";
import { browserReferenceBookV1, chooseStartupDocumentV1, keepUnmergedV1, storeRecoveredV1, watchStartV1, openingAfterStallV1, openingOverV1, followNewerV1, visibleWaitV1, drawingFailedToLoadV1, START_WATCH_V1, takeOpeningFaultV1, freshHistoryV1, settleForHandoverV1, readLastDocumentV1, writeLastDocumentV1, rememberRecoveryIntentV1, takeRecoveryIntentV1, type BrowserDocumentRoleV1 } from "../🧭️session/🟦️.ts";
import { pluginUiRefusedV1 } from "../../🔌️PluginRuntime/🧺️handle-ui-intake/rejection.ts";
import { awaitBrowserOpeningPhaseV1, browserLibraryBlobsV1, createBrowserDocumentV1, createCreatedDocumentsV1, openBrowserDocumentV1, type BrowserDocumentProgramV1 } from "../🚪️opening/🟦️.ts";
import { BrowserSaveStateV1, browserSaveTruthV1, leaveAsksV1, saveStateNameV1 } from "../💾️save-state/🟦️.tsx";
import { localizedLabelTextV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import { BusySignV1 } from "../../🏛️ShellHost/⏳️busy-sign/🟦️.tsx";
import { startingCoverV1 } from "../🚪️starting-cover/🟦️.ts";
import { beyondStorageV1, storageLimitTextV1, storageLimitV1 } from "../🧱️storage-limit/🟦️.ts";
import { StorageLimitNoticeV1 } from "../🧱️storage-limit/🟦️.tsx";
import { StuckProgramCoverV1 } from "../🪤️stuck-program/🟦️.tsx";
import { calmBeforeCameraV1, choiceAfterOpeningV1, DocumentSwitchDiscardCancelledV1 } from "../../🏛️ShellHost/🔀️document-switch/🟦️.ts";
import { DocumentSwitchCoverV1 } from "../../🏛️ShellHost/🔀️document-switch/🟦️.tsx";
import { keptWindowConfigsV1 } from "../../💾️kept-view/🪟️window-configs/🟦️.ts";
import { archiveByteFileLinesV1, archiveDeclaresByteFilesV1, byteReferenceLinesV1, readArchiveByteReferencesV1 } from "../../🏛️ShellHost/📤️document-transfer-tabs/📦️archive-byte-references/🟦️.ts";
import { archiveByteFileStoreV1 } from "../../🏛️ShellHost/📤️document-transfer-tabs/🫧️byte-files/🟦️.ts";
import { withSavedBrowserByteCustodyV1 } from "../../../../../🏪️store/🌐️browser-store/🔒️custody/🧱️active/🟦️.ts";
import { BrowserCustodyUnavailableV1 } from "../../../../../🏪️store/🌐️browser-store/🔒️custody/🟦️.ts";
import { bindBrowserCustodyRecoveryV1, startBrowserCustodyRecoveryV1 } from "../../../../../🏪️store/🌐️browser-store/🔒️custody/🔄️sweep/🟦️.ts";
import { keepBrowserImagesV1, withTemporaryBrowserImagesV1, type BrowserArchiveBlobSourceV1 } from "../../../../../🏪️store/🌐️browser-store/🫧️images/🟦️.ts";
import { withActiveBrowserCustodyV1 } from "../../../../../🏪️store/🌐️browser-store/🔒️custody/🧱️active/🟦️.ts";
import { createBrowserArchiveLaneV1 } from "../../../../../🏪️store/🌐️browser-store/🛤️archive-lane/🟦️.ts";
import { abandonProgramContentV1, reclaimProgramContentV1 } from "../../🏛️ShellHost/🚪️program-retirement/🟦️.ts";

/** 🪪️ Preserves the exact stored version identity for the library custody check. */
export function browserRecoverySelectionV1(kind: BrowserRecoverySelectionV1["kind"], value: unknown): BrowserRecoverySelectionV1 | null {
  if (value === null || typeof value !== "object") return null;
  const { revision, savedAt, bytes } = value as Record<string, unknown>;
  if (typeof revision !== "number" || !Number.isSafeInteger(revision) || revision < 1 || typeof savedAt !== "number" || !Number.isFinite(savedAt) || (!ArrayBuffer.isView(bytes) || Object.prototype.toString.call(bytes) !== "[object Uint8Array]")) return null;
  return { kind, revision, savedAt, bytes: bytes as Uint8Array };
}

type BrowserByteStoreV1 = Pick<ReturnType<typeof archiveByteFileStoreV1>, "get" | "pin" | "hold">;
type BrowserByteCapturePortV1 = Readonly<{ handle: PluginWasmHandle; app: AppDefinition; instanceId: number; signal: AbortSignal; source?: BrowserArchiveBlobSourceV1 }>;

/** 🔒️ Resolves source references first, then pins and commits under one live document custody. */
export async function openBrowserStorageWithAuthorityV1<T>(locks: Pick<LockManager, "request"> | undefined, open: () => Promise<T>): Promise<T> {
  if (!locks || typeof locks.request !== "function") throw new BrowserStoreErrorV1("unavailable");
  return open();
}

export async function commitBrowserArchiveV1(port: Readonly<{ store: BrowserStoreV1; locks: Pick<LockManager, "request"> | undefined; id: string; archive: Uint8Array; blobs: BrowserByteStoreV1; schema?: string; epoch?: number; signal?: AbortSignal; current?(): boolean; missing?(hash: string): void; prepare(): Promise<Readonly<{ lines: readonly string[]; additional?: readonly string[]; source?: BrowserArchiveBlobSourceV1 }>> }>): ReturnType<BrowserStoreV1["write"]> {
  const check = () => { port.signal?.throwIfAborted(); if (port.current && !port.current()) throw new Error("browser-document.program-retired"); };
  check();
  const prepared = await port.prepare();
  check();
  const commit = async ({ custody, holder }: Parameters<Parameters<typeof withActiveBrowserCustodyV1>[3]>[0]) => {
    check();
    const additional = prepared.additional ?? [];
    if (additional.length) {
      const missing = await port.blobs.hold(holder, additional);
      if (missing.length && !port.missing) throw new Error("browser-document.reference-unavailable");
      for (const hash of missing) port.missing?.(hash);
    }
    const kept = await keepBrowserImagesV1(port.blobs, port.id, prepared.lines, port.signal, undefined, prepared.source, port.missing, custody);
    const references = [...new Set([...additional, ...kept])];
    for (let attempt = 0; ; attempt++) {
      check();
      const expected = port.epoch === undefined ? null : (await port.store.read(port.id))?.revision ?? null;
      check();
      const result = await port.store.write(port.id, port.archive, expected, { ...(port.schema === undefined ? {} : { schema: port.schema }), references, ...(port.epoch === undefined ? {} : { epoch: port.epoch }), custody });
      if (result.ok || result.reason !== "conflict" || port.epoch === undefined || attempt >= 4) return result;
    }
  };
  return port.epoch === undefined
    ? withActiveBrowserCustodyV1(port.store, port.locks, port.id, commit)
    : createBrowserArchiveLaneV1(async () => port.store, undefined, port.locks).withWriterCustody(port.id, port.epoch, commit);
}

/** 🚩️ Whether this build keeps documents in the browser. */
export const shellBrowserDocumentsV1 = (flag: string | undefined, dataDirectory?: string): boolean => flag === "1" && (dataDirectory === undefined || dataDirectory === "/@browser" || dataDirectory.startsWith("/@browser/"));

const browserHistoryRows: ReadonlySet<string> = new Set(["framework.history.commitCheckpoint", "framework.history.checkin"]);

/** 📜️ Only the page owner starts a browser library and omits manual check-in rows. */
export function browserHistoryExclusionsV1(owner: boolean, flag: string | undefined, directory?: string) {
  return owner && shellBrowserDocumentsV1(flag, directory) ? browserHistoryRows : undefined;
}

export type ShellDocumentReceiptV1 = Readonly<{ runtimeKey: string; clientInstanceId: string }>;
type BrowserBindingV1 = Extract<PersistenceBinding, { kind: "browser" }>;
type RecoveryProgramV1 = Readonly<{ handle: PluginWasmHandle; instanceId: number; receipt: ShellDocumentReceiptV1 }>;

export type ShellDocumentTaskV1 = Readonly<{ signal: AbortSignal; progress(completed: number, total: number | null): void }>;
/** 🔌️ What the library needs of the running shell. */
export type ShellDocumentHostV1 = Readonly<{
  programs(): readonly Readonly<{ handle: PluginWasmHandle; app: AppDefinition }>[];
  primaryApp(): AppDefinition | null;
  initializeNew?(handle: PluginWasmHandle, app: AppDefinition, instanceId: number, task: ShellDocumentTaskV1): Promise<void>;
  restoreMenuFocus?(): void;
  captureRevision?(handle: PluginWasmHandle, app: AppDefinition, instanceId: number, key: string): Promise<() => boolean>;
  attach(handle: PluginWasmHandle, app: AppDefinition, instanceId: number, documentId: string, key: string, binding?: Extract<PersistenceBinding, { kind: "browser" }>): Promise<ShellDocumentReceiptV1 | null>;
  currentProgram(handle: PluginWasmHandle, app: AppDefinition, instanceId: number): boolean;
  activeKey?(): string | null;
  activeWriter?(key: string): Extract<PersistenceBinding, { kind: "browser" }> | null;
  readArchive?(key: string, signal: AbortSignal): Promise<Uint8Array>;
  beforeReplace?(signal: AbortSignal): Promise<() => Promise<void>>;
  publish(handle: PluginWasmHandle, app: AppDefinition, instanceId: number, name: string, task: ShellDocumentTaskV1): Promise<boolean>;
  instance?(): number | null;
  /** ⏳️ Waits until every input already given to the shown program has run. */
  quiesce?(): Promise<boolean | void>;
  /** ⏳️ Whether the shown document is still being read back. */
  opening?(): boolean;
  /** 💬️ Says one sentence to the person. */
  notify?(sentence: string, action?: Readonly<{ label: string; available(): boolean; run(): void }>): void;
  close(receipt: ShellDocumentReceiptV1): void;
  destroy(handle: PluginWasmHandle, instanceId: number): Promise<void>;
  transfer(name: string, signal: AbortSignal, run: (task: ShellDocumentTaskV1) => Promise<void>): Promise<void>;
  /** 📥️ Imports a document archive as a new document and says whether it did; a refusal is told by the shell. */
  importArchive(file: File): Promise<boolean>;
}>;

const libraries = new WeakMap<object, ReturnType<typeof createShellDocumentsV1>>();

/** 📚️ Shares the library and writer bindings across the windows of one mounted shell. */
export function documentsForShellV1(root: object) {
  const current = libraries.get(root);
  if (current) return current;
  const library = createShellDocumentsV1(documentActivityForRootV1(root));
  libraries.set(root, library);
  return library;
}

function createShellDocumentsV1(activity: ReturnType<typeof documentActivityForRootV1>) {
  const { documentSwitchesV1, openingStateV1, currentSignsV1, renewSignsV1, askCameraV1, cameraThereV1, noteLoadedArchiveV1, loadedBytesV1 } = activity;

  async function attachBrowserProgramV1(host: ShellDocumentHostV1, handle: PluginWasmHandle, app: AppDefinition, instanceId: number, documentId: string, key: string, role: BrowserDocumentRoleV1, signal: AbortSignal): Promise<ShellDocumentReceiptV1 | null> {
    signal.throwIfAborted();
    if (role === "viewer") return host.attach(handle, app, instanceId, documentId, key, { kind: "browser", dataClass: "persistedLocalOnly", key });
    return browserDocumentWritersV1.open(key, { handle, instanceId }, signal, binding => host.attach(handle, app, instanceId, documentId, key, binding));
  }

  async function startShellProgramV1(host: ShellDocumentHostV1, schema: string, name: string, task: ShellDocumentTaskV1, role: BrowserDocumentRoleV1, started: (document: ActiveDocument) => void): Promise<BrowserDocumentProgramV1 | null> {
    const primary = host.primaryApp(), wanted = schema || primary?.io?.artifactSchema;
    const editors = host.programs().filter(({ app }) => app.io?.artifactSchema === wanted && parseSurfaceAppId(app.id).role === role);
    const found = editors.find(({ app }) => app.id === primary?.id) ?? editors[0];
    if (found === undefined) return null;
    const { handle, app } = found;
    if (!handle.loadAppDocumentArchive || !handle.readAppDocumentArchive) return null;
    const instanceId = await handle.createApp(app.id, browserActorV1());
    const document: ActiveDocument = { handle, app, instanceId, role };
    started(document);
    let receipt: ShellDocumentReceiptV1 | null = null;
    return {
      load: async (archive, signal, revision) => {
        document.revision = revision;
        await handle.loadAppDocumentArchive!(instanceId, decodeDocumentArchiveBytes(archive), signal, (status) => task.progress(status.completed, status.total));
        signal.throwIfAborted();
        noteLoadedArchiveV1(`${handle.pluginId}:${instanceId}`, archive);
      },
      initializeNew: async () => { await host.initializeNew?.(handle, app, instanceId, task); },
      archive: async () => {
        const present = encodeDocumentArchiveBytes(await handle.readAppDocumentArchive!(instanceId, task.signal));
        task.signal.throwIfAborted();
        noteLoadedArchiveV1(`${handle.pluginId}:${instanceId}`, present, false);
        return present;
      },
      identity: async () => {
        const documentId = (await handle.readAppDocumentIdentity(instanceId)).parent_document_id;
        task.signal.throwIfAborted();
        if (documentId !== null) await keptWindowConfigsV1.restore(handle, instanceId, documentId, task.signal);
        task.signal.throwIfAborted();
        return documentId;
      },
      attach: async (documentId, key) => {
        task.signal.throwIfAborted();
        await takeLeaveOfTwinV1(host, handle, instanceId, documentId, key, task.signal);
        task.signal.throwIfAborted();
        receipt = await attachBrowserProgramV1(host, handle, app, instanceId, documentId, key, role, task.signal);
        document.receipt = receipt ?? undefined;
        return receipt !== null;
      },
      publish: (label) => host.publish(handle, app, instanceId, label || name, task),
      discard: async () => {
        if (receipt !== null) host.close(receipt);
        await host.destroy(handle, instanceId).catch((error: unknown) => console.error("[os-shell] browser document instance retirement failed", error));
      },
    };
  }

  type Session = Readonly<{ store: BrowserStoreV1; library: BrowserLibraryV1; references(id: string): readonly string[]; blobs: BrowserBlobsV1; tab: BrowserTabV1; persistence?: BrowserPersistenceV1 }>;
  type ActiveDocument = Readonly<{ handle: PluginWasmHandle; app: AppDefinition; instanceId: number; role: BrowserDocumentRoleV1 }> & { receipt?: ShellDocumentReceiptV1; revision?: number };
  let active: ActiveDocument | null = null;
  let drainedHandover: ActiveDocument | null = null;
  let detachedCopy: Readonly<{ document: ActiveDocument; source: string; copy: string }> | null = null;
  let unfollow: (() => void) | undefined, followGeneration = 0;
  const follow = (id: string, role: BrowserDocumentRoleV1 | undefined, opened: number | undefined): void => {
    const generation = ++followGeneration;
    unfollow?.();
    unfollow = undefined;
    if (role !== "viewer" || opened === undefined) return;
    void browserSession().then(({ store }) => {
      if (generation !== followGeneration || state.activeId !== id || state.viewer !== true || unfollow !== undefined) return;
      unfollow = followNewerV1({ id, opened, subscribe: (listener) => store.subscribe(listener), head: () => store.committedRevision(id), show: () => { if (state.activeId === id && state.viewer === true && state.handover === undefined) reopen(id, "viewer"); }, quiet: 1_500, delay: (run, milliseconds) => { const waiting = setTimeout(run, milliseconds); return () => clearTimeout(waiting); } });
    });
  };
  const shown = (id: string, document: ActiveDocument | null): void => {
    trackDocumentPictureV1(id, document);
    if (state.activeId !== null && state.activeId !== id) browserDocumentWritersV1.releaseIfUnused(tab, state.activeId);
    active = document;
    writeLastDocumentV1(() => globalThis.localStorage, id, () => globalThis.sessionStorage);
    publish({ shown: false, activeId: id, command: undefined, rename: undefined, viewer: document?.role === "viewer", handover: undefined, ...(document?.role === "editor" ? { cut: false } : {}) });
    follow(id, document?.role, document?.revision);
  };
  let tab: BrowserTabV1 | null = null;

  /** 🪪️ The one author of this browser's edits: the same after a reload, so what was done before can still be undone. */
  const browserActorV1 = (): string => {
    const key = `${BROWSER_STORE_POLICY_V1.name}:actor`, held = globalThis.localStorage?.getItem(key);
    if (held) return held;
    const actor = `client-${crypto.randomUUID()}`;
    globalThis.localStorage?.setItem(key, actor);
    return actor;
  };

  /** 🕊️ Whether this tab can no longer write a stored document: it never held the claim, or another tab took it. Such a document needs no saving when its program retires. */
  const browserWriteGoneV1 = (binding: Readonly<{ kind: string; key?: string; epoch?: number }>): boolean => binding.kind === "browser" && binding.key !== undefined && (binding.epoch === undefined || tab?.epoch(binding.key) !== binding.epoch);

  /** 🔗️ The binding of a stored document: it writes only under the claim this tab holds. */
  const browserBindingV1 = (key: string, handle?: PluginWasmHandle, instanceId?: number) => {
    if (handle !== undefined && instanceId !== undefined) {
      const binding = browserDocumentWritersV1.binding(key, { handle, instanceId });
      return binding.epoch !== undefined && tab?.epoch(key) === binding.epoch ? binding : { kind: "browser" as const, dataClass: "persistedLocalOnly" as const, key };
    }
    const epoch = tab?.epoch(key);
    return { kind: "browser" as const, dataClass: "persistedLocalOnly" as const, key, ...(epoch === undefined ? {} : { epoch }) };
  };
  let session: Promise<Session> | null = null;
  const browserSession = (): Promise<Session> => session ??= (async () => {
    const locks = globalThis.navigator?.locks;
    const store = await openBrowserStorageWithAuthorityV1(locks, async () => createBrowserStoreV1(await openIndexedRecordStoreV1(), typeof BroadcastChannel === "undefined" ? {} : { channel: new BroadcastChannel(BROWSER_STORE_POLICY_V1.name) }));
    const blobs = browserLibraryBlobsV1(browserBlobStore({ factory: globalThis.indexedDB, storage: globalThis.navigator?.storage }));
    const library = browserLibraryV1(store, blobs);
    const stopRecovery = bindBrowserCustodyRecoveryV1(() => startBrowserCustodyRecoveryV1(store, blobs, locks!, { onError: (error) => console.warn("[browser-custody] recovery failed", error) }), typeof window === "undefined" ? undefined : window);
    store.onRetired(stopRecovery);
    const storage = globalThis.navigator?.storage;
    persistOnFirstSaveV1(store, storage, (persistence) => publish({ persistence }));
    const references = browserReferenceBookV1(typeof BroadcastChannel === "undefined" ? undefined : new BroadcastChannel(BROWSER_STORE_POLICY_V1.name));
    tab = createBrowserTabV1({ store, locks: globalThis.navigator?.locks, channel: new BroadcastChannel(BROWSER_STORE_POLICY_V1.name), hooks: { handOver, handedOver: (id) => reopen(id, "viewer"), handoverCancelled: (id) => { if (state.activeId === id && state.handover === "giving") { drainedHandover = null; publish({ handover: undefined, cut: false }); } }, lost } });
    return { store, library, references, blobs, tab, persistence: (await storage?.persisted?.().catch(() => false)) ? ("persisted" as const) : undefined };
  })().catch((error: unknown) => { session = null; throw error; });

  /** 🎟️ Lends the library’s owning tab to browser-backed document attachments. */
  const browserDocumentTabV1 = async (): Promise<BrowserTabV1> => (await browserSession()).tab;
  const savedBrowserBlobHashesV1 = async (key: string): Promise<readonly string[]> => (await browserSession()).store.references(key);
  const withSavedBrowserBlobCustodyV1 = async (key: string, hashes: readonly string[], current: () => boolean, release: () => Promise<boolean>): Promise<boolean> => {
    const { store } = await browserSession();
    const blobs = browserBlobStore({ factory: globalThis.indexedDB, storage: globalThis.navigator?.storage });
    return withSavedBrowserByteCustodyV1(store, blobs, globalThis.navigator?.locks, key, hashes, current, release);
  };
  const browserDocumentWritersV1 = createBrowserDocumentWritersV1(browserDocumentTabV1, () => host?.notify?.(documentLibraryTextV1(globalThis.document?.documentElement.lang || "en", "otherEntry")));
  const releaseBrowserDocumentBindingV1 = browserDocumentWritersV1.release;
  const browserRecoveryStoredV1 = async (key: string): Promise<boolean> => (await (await browserSession()).store.committedRevision(key)) !== null;

  /** 🔍️ Matches a browser document to the exact program attachment the recovery started with. */
  function browserRecoveryOwnerV1(previous: RecoveryProgramV1, key: string): ActiveDocument | null {
    if (state.activeId !== key || active?.handle !== previous.handle || active.instanceId !== previous.instanceId) return null;
    const receipt = active.receipt;
    return receipt?.runtimeKey === previous.receipt.runtimeKey && receipt.clientInstanceId === previous.receipt.clientInstanceId ? active : null;
  }

  /** 🎟️ Keeps the shown library document's attachment with its writer claim during the restart. */
  function browserRecoveryBindingV1(previous: RecoveryProgramV1, bindings: readonly PersistenceBinding[]): BrowserBindingV1 | undefined {
    return bindings.find((binding): binding is BrowserBindingV1 => {
      if (binding.kind !== "browser" || binding.key === undefined) return false;
      const document = browserRecoveryOwnerV1(previous, binding.key);
      return document?.role === "viewer" || document?.role === "editor" && browserDocumentWritersV1.binding(binding.key, previous) === binding;
    });
  }

  /** 🛟️ Accepts a restored attachment only while this library still owns the same document. */
  async function adoptRecoveredBrowserDocumentV1(previous: RecoveryProgramV1, instanceId: number, binding: BrowserBindingV1, attach: (binding: BrowserBindingV1) => Promise<ShellDocumentReceiptV1 | null>): Promise<boolean> {
    const key = binding.key;
    if (key === undefined) return false;
    const document = browserRecoveryOwnerV1(previous, key);
    const bound = host;
    if (document === null || bound === null) return false;
    const visible = () => browserRecoveryOwnerV1(previous, key) === document && host?.instance?.() === instanceId && host.currentProgram(previous.handle, document.app, instanceId);
    const open = async (replacement: BrowserBindingV1) => {
      if (!visible()) return null;
      const receipt = await attach(replacement);
      if (receipt !== null && !visible()) {
        bound.close(receipt);
        return null;
      }
      return receipt;
    };
    const result = document.role === "viewer"
      ? { receipt: await open(binding), adopted: true }
      : await browserDocumentWritersV1.rebind(binding, previous, { handle: previous.handle, instanceId }, open);
    if (!result?.receipt) return false;
    if (!result.adopted || !visible()) {
      bound.close(result.receipt);
      return false;
    }
    active = { ...document, instanceId, receipt: result.receipt };
    trackDocumentPictureV1(key, active);
    return true;
  }

  /** 🪧️ Observes the current stored name of one browser document. */
  function useBrowserDocumentNameV1(key: string | undefined): string | null {
    const [entry, setEntry] = React.useState<Readonly<{ key: string; name: string | null }> | null>(null);
    React.useEffect(() => {
      if (key === undefined) return;
      let live = true, stop = (): void => {};
      void browserSession().then(({ library }) => {
        if (live) stop = observeBrowserDocumentNameV1(library, key, name => setEntry({ key, name }));
      }, () => { if (live) setEntry(null); });
      return () => { live = false; stop(); };
    }, [key]);
    return entry && entry.key === key ? entry.name : null;
  }

  type ViewState = Readonly<{ shown: boolean; activeId: string | null; openingId?: string; reopening?: boolean; stalled?: Readonly<{ id: string; name: string }>; unstored?: boolean; viewer?: boolean; cut?: boolean; retryStore?(): void; handover?: "giving" | "lost" | "busy"; persistence?: BrowserPersistenceV1; unsaved?: boolean; failure?: Readonly<{ code: string; message?: string }>; command?: Readonly<{ kind: DocumentLibraryCommandV1; serial: number }>; rename?: Readonly<{ key: string; serial: number }> }>;
  let host: ShellDocumentHostV1 | null = null;
  let state: ViewState = { shown: false, activeId: null };
  const listeners = new Set<() => void>();
  const publish = (next: Partial<ViewState>): void => { state = { ...state, ...next }; for (const listener of listeners) listener(); };

  const RELOADED_KEY = "semio-local-documents:reopened:";

  /** 🧨️ Test builds only, never a release: `VITE_S_OPENING_FAULT=on` lets [`takeOpeningFaultV1`] force a fault. The variable is
   * read literally, so a build that defines it otherwise drops the hook. */
  const openingFaultV1 = (opening: "start" | "later") => (import.meta.env?.VITE_S_OPENING_FAULT === "on" ? takeOpeningFaultV1(globalThis.localStorage, globalThis.sessionStorage, opening) : null);

  /** 🩺️ [`watchStartV1`] of one opening of this page. The start is judged by the picture on the canvas, a later opening by the
   * program coming to rest; an opening without a camera is not judged ([`cameraThereV1`]). */
  function watchThisOpeningV1(id: string, program: string, name: string, bound: Promise<unknown>, shown: Promise<unknown>, signs: ReturnType<typeof currentSignsV1>): void {
    let changed = false, touched = false;
    const superseded = () => currentSignsV1() !== signs || (state.activeId !== null && state.activeId !== id);
    const touch = (): void => { touched = true; };
    for (const type of ["keydown", "pointerdown"] as const) globalThis.addEventListener?.(type, touch, { capture: true });
    const untouch = (): void => { for (const type of ["keydown", "pointerdown"] as const) globalThis.removeEventListener?.(type, touch, { capture: true }); };
    void browserSession().then(({ store }) => {
      const stop = store.subscribe((change) => { if (change.id === id) changed = true; });
      void signs.answered.then(async () => {
        const opened = loadedBytesV1(program);
        if (opened !== undefined && !superseded()) await store.prove(id, opened);
      }).catch((error: unknown) => console.warn("[os-shell] the opened version could not be marked", error));
      openingOverV1({ answered: signs.answered, shown, viewer: () => state.viewer === true, superseded, end: () => openingStateV1.end() });
      const stuck = (): void => {
        if (!documentSwitchesV1.choiceMark().running) documentSwitchesV1.current()?.end();
        publish({ shown: true, stalled: { id, name } });
        openingAfterStallV1({
          changed: changed || state.unsaved === true,
          answered: signs.answered,
          shown,
          superseded,
          end: () => openingStateV1.end(),
          clear: () => { if (state.stalled?.id === id) publish({ stalled: undefined, shown: false }); },
        });
      };
      void watchStartV1({
        bound,
        delivered: signs.delivered,
        answered: signs.answered,
        shown,
        refused: pluginUiRefusedV1(program),
        confirmed: signs.confirmed,
        camera: () => state.viewer !== true && cameraThereV1(signs),
        changed: () => changed || touched || state.unsaved === true,
        superseded,
        stored: async () => (await store.read(id)) !== null,
        wait: (milliseconds) => visibleWaitV1(milliseconds, {
          hidden: () => globalThis.document?.visibilityState === "hidden",
          subscribe: (listener) => { globalThis.document?.addEventListener("visibilitychange", listener); return () => globalThis.document?.removeEventListener("visibilitychange", listener); },
        }),
        now: Date.now,
        reloadedAt: () => { try { const storage = globalThis.sessionStorage; return storage ? Number(storage.getItem(RELOADED_KEY + id) ?? 0) || null : Date.now(); } catch { return Date.now(); } },
        reload: (at) => {
          try { const storage = globalThis.sessionStorage; if (!storage) { stuck(); return; } storage.setItem(RELOADED_KEY + id, String(at)); if (storage.getItem(RELOADED_KEY + id) !== String(at)) { stuck(); return; } } catch { stuck(); return; }
          if (!rememberRecoveryIntentV1(() => globalThis.sessionStorage, id)) { stuck(); return; }
          writeLastDocumentV1(() => globalThis.localStorage, id, () => globalThis.sessionStorage);
          globalThis.location.reload();
          publish({ reopening: true });
        },
        stuck,
        log: (line) => console.warn(`[os-shell] ${line}`),
      }).then((outcome) => {
        if (outcome === "alive" && !superseded()) openingStateV1.end();
      }).finally(() => { stop(); untouch(); });
    });
  }

  /** 📂️ The program answered that it has the document open and stores it: the sign of life every kind of window has, also one without a camera. */
  const documentOpenV1 = (signs: ReturnType<typeof currentSignsV1>): void => {
    signs.deliver();
    signs.answer();
  };

  /** 🧘️ Once the program of an opening rests, asks for its camera; a document without one has nothing left to wait for, so its cover ends. */
  function restOpeningV1(document: ActiveDocument, signs: ReturnType<typeof currentSignsV1>): Promise<void> {
    return calmBeforeCameraV1(document.handle, document.instanceId, signs).then(() => {
      if (currentSignsV1() !== signs) return;
      askCameraV1();
      if (!cameraThereV1(signs)) openingStateV1.end();
    });
  }

  /** 🩺️ Watches a drawing opened after the start: it must come to rest and confirm its camera. */
  function watchLaterOpeningV1(id: string, name: string, document: ActiveDocument, signs: ReturnType<typeof currentSignsV1>): void {
    documentOpenV1(signs);
    const rest = restOpeningV1(document, signs);
    watchThisOpeningV1(id, `${document.handle.pluginId}:${document.instanceId}`, name, Promise.resolve(), rest, signs);
  }

  /** 🚦️ From the moment the start chose its document until the shell has bound it, nothing else may replace what it shows. */
  let starting = false;
  let boundStart: () => void = () => {};
  const documentStartingV1 = (): boolean => starting;

  /** 👁️ The one start view of this page: the shell binds itself on every render, menu entries show the view. It stays until a document is open, so nothing is drawn that is not kept. */
  const documentLibraryViewV1 = Object.freeze({
    bind: (next: ShellDocumentHostV1 | null): void => {
      host = next;
      if (next === null || pending === null || next.instance?.() !== pending.instanceId) return;
      const opened = pending;
      pending = null;
      boundStart();
      setTimeout(() => void attachBrowserProgramV1(next, opened.handle, opened.app, opened.instanceId, opened.documentId, opened.key, opened.role, new AbortController().signal).then(
        (receipt) => {
          if (receipt === null) return publish({ shown: true });
          shown(opened.key, { ...opened, receipt });
          if (opened.recovered) next.notify?.(localizedLabelTextV1({ en: browserStoreTextV1("en", "recovered"), de: browserStoreTextV1("de", "recovered") }, opened.locale));
          documentOpenV1(currentSignsV1());
          void restOpeningV1(opened, currentSignsV1()).catch((error: unknown) => console.warn("[os-shell] the startup document did not come to rest", error));
        },
        (error: unknown) => { console.error("[os-shell] the startup document could not be bound", error); publish({ shown: true }); },
      ).finally(() => {
        starting = false;
        void opened.releaseReservation();
      }), 0);
    },
    show: (kind?: DocumentLibraryCommandV1): void => publish({ shown: true, rename: undefined, ...(kind ? { command: { kind, serial: (state.command?.serial ?? 0) + 1 } } : {}) }),
    rename: (key: string): void => { if (host?.activeWriter?.(key) != null) publish({ shown: true, rename: { key, serial: (state.rename?.serial ?? 0) + 1 } }); },
    subscribe: (listener: () => void): (() => void) => { listeners.add(listener); return () => { listeners.delete(listener); }; },
    snapshot: (): ViewState => state,
    captureRevision: async (handle: PluginWasmHandle, app: AppDefinition, instanceId: number, key: string) => {
      if (!host?.captureRevision) throw new Error("fresh-history.revision-unavailable");
      return host.captureRevision(handle, app, instanceId, key);
    },
  });

  const trackDocumentPictureV1 = createDocumentPictureTrackerV1(documentLibraryViewV1, async () => (await browserSession()).store);

  /** 🍔️ The File menu entries of a shell that keeps its documents in the browser; none otherwise. */
  function documentLibraryMenuEntriesV1(locale: string): readonly Readonly<{ id: string; label: string; category: "open"; onSelect(): void }>[] {
    if (host === null || state.unstored) return [];
    return [
      { id: "documents.show", label: `${documentLibraryTextV1(locale, "title")}…`, category: "open", onSelect: () => documentLibraryViewV1.show() },
      { id: "documents.create", label: documentLibraryTextV1(locale, "create"), category: "open", onSelect: () => documentLibraryViewV1.show("create") },
      { id: "documents.open-file", label: `${documentLibraryTextV1(locale, "openFile")}…`, category: "open", onSelect: () => documentLibraryViewV1.show("open-file") },
      ...(state.activeId === null ? [] : [{ id: "documents.take-over", label: documentLibraryTextV1(locale, "takeOver"), category: "open" as const, onSelect: takeOver }]),
      ...(state.activeId === null || state.viewer ? [] : [{ id: "documents.fresh-history", label: documentLibraryTextV1(locale, "freshHistory"), category: "open" as const, onSelect: () => startFreshHistoryV1(locale) }]),
    ];
  }

  async function openedVersionV1(id: string): Promise<BrowserRecoverySelectionV1 | null> {
    const { store } = await browserSession(), kept = browserRecoverySelectionV1("proven", await store.proven(id));
    if (kept === null) return null;
    const newest = await store.read(id).catch(() => null);
    return newest !== null && !newest.recovered && newest.revision === kept.revision ? null : kept;
  }

  /** 🔖️ Whether a version of a drawing that opened once is kept beside the newest one. */
  const hasOpenedVersionV1 = (id: string): Promise<boolean> => openedVersionV1(id).then((kept) => kept !== null, () => false);

  /** 🧬️ Opens kept bytes of a drawing as a new one, with the images it names, and leaves that drawing as it is. */
  async function openAsNewV1(id: string, selection: BrowserRecoverySelectionV1, name: string): Promise<void> {
    const { library } = await browserSession(), key = await library.copyVersion(id, name, selection);
    if (rememberRecoveryIntentV1(() => globalThis.sessionStorage, key)) { writeLastDocumentV1(() => globalThis.localStorage, key, () => globalThis.sessionStorage); globalThis.location.reload(); }
    else await reopenV1(key);
  }

  /** 💾️ Writes a stored drawing and every byte file it names to a file of the person's, from the store alone; `false` when one
   * of them could not be read and the file is without it. */
  async function saveStoredV1(locale: string, id: string, name: string): Promise<boolean> {
    const { store, blobs } = await browserSession(), file = await storedDocumentFileV1(store, blobs, id, name);
    await saveBrowserFileV1({ document: globalThis.document }, file.name, file.bytes, { description: documentLibraryTextV1(locale, "fileKind"), mime: BROWSER_DOCUMENT_FILE_V1.mime, extension: BROWSER_DOCUMENT_FILE_V1.extension as `.${string}` });
    return file.complete;
  }

  /** 🧰️ The backup a recovery screen offers of drawing `key` of this browser's library, the open one unless named: the file the
   * library saves, with its byte files; `undefined` where the library keeps no such drawing. */
  function storedBackupV1(locale: string, key: string | undefined = state.activeId ?? state.openingId): (() => Promise<void>) | undefined {
    if (key === undefined || state.unstored) return undefined;
    return () => saveStoredV1(locale, key, documentLibraryTextV1(locale, "untitled")).then(
      (complete) => { if (!complete) host?.notify?.(documentLibraryTextV1(locale, "savedWithoutImages")); },
      (error: unknown) => {
        console.error("[os-shell] the stored drawing could not be taken", error);
        host?.notify?.(documentLibraryTextV1(locale, "unreadableStored"));
      },
    );
  }

  /** 🧊️ Says that a drawing's load stood still and offers the three ways on; none of them writes to that drawing. */
  function StalledDocumentV1({ locale, id, name, sentence = "stalled" }: Readonly<{ locale: string; id: string; name: string; sentence?: "stalled" | "takesLong" }>): React.ReactElement {
    const { notice: said, setNotice: setSaid, save: saveBackup, saving } = useStoredBackupNoticeV1();
    const act = (work: () => Promise<unknown>) => () => void work().catch((error: unknown) => {
      console.error("[os-shell] the stored drawing could not be taken", error);
      setSaid("unreadableStored");
    });
    const [opened, setOpened] = React.useState<number>();
    React.useEffect(() => { void openedVersionV1(id).then((kept) => setOpened(kept?.savedAt), () => setOpened(undefined)); }, [id]);
    const openPrevious = act(async () => {
      const selection = browserRecoverySelectionV1("previous", await (await browserSession()).store.previous(id));
      if (selection === null) return setSaid("noPrevious");
      await openAsNewV1(id, selection, documentLibraryTextV1(locale, "previousName", { name }));
    });
    const openOpened = act(async () => {
      const kept = await openedVersionV1(id);
      if (kept === null) return setSaid("noPrevious");
      await openAsNewV1(id, kept, documentLibraryTextV1(locale, "previousName", { name }));
    });
    const saveStored = act(async () => {
      await saveBackup(() => saveStoredV1(locale, id, name));
    });
    const actionClass = "min-h-[24px] min-w-0 grow px-single py-single hover:bg-muted/40 pointer-coarse:min-h-[44px] [overflow-wrap:anywhere]";
    return <SharedBorderRow role="alert" wrap edges={["bottom"]} scrollable={{ frameClassName: "z-10 max-h-[45%] shrink-0 bg-background" }} className="text-sm">
      <p data-shared-border-cell="" className="min-w-0 grow px-double py-single [overflow-wrap:anywhere]">{documentLibraryTextV1(locale, said ?? sentence, { name })}</p>
      <button type="button" {...sharedBorderlessBoxProps} data-shared-border-cell="" className={actionClass} onClick={() => globalThis.location.reload()}>{documentLibraryTextV1(locale, "reload")}</button>
      {opened !== undefined && <button type="button" {...sharedBorderlessBoxProps} data-shared-border-cell="" className={actionClass} onClick={openOpened}>{documentLibraryTextV1(locale, "openOpened", { time: new Date(opened).toLocaleString(locale) })}</button>}
      <button type="button" {...sharedBorderlessBoxProps} data-shared-border-cell="" className={actionClass} onClick={openPrevious}>{documentLibraryTextV1(locale, "openPrevious")}</button>
      {saving ? <p role="status" data-shared-border-cell="" className="px-single py-single">{documentLibraryTextV1(locale, "working")}</p> : null}
      <button type="button" {...sharedBorderlessBoxProps} data-shared-border-cell="" className={actionClass} disabled={saving} onClick={saveStored}>{documentLibraryTextV1(locale, "saveStored")}</button>
    </SharedBorderRow>;
  }

  function ShownDocumentLibrary({ locale, view }: Readonly<{ locale: string; view: ViewState }>): React.ReactElement {
    const [ready, setReady] = React.useState<Session | null>(null);
    const [unreadable, setUnreadable] = React.useState(false);
    const overlay = React.useRef<HTMLDivElement | null>(null);
    React.useEffect(() => { browserSession().then(setReady, () => setUnreadable(true)); }, []);
    React.useEffect(() => {
      const covered = [...(overlay.current?.parentElement?.children ?? [])].filter((element): element is HTMLElement => element !== overlay.current && element instanceof HTMLElement && !element.inert);
      for (const element of covered) element.inert = true;
      return () => { for (const element of covered) element.inert = false; };
    }, []);
    const opening = (name: string, signal: AbortSignal, run: OpeningRun) => openInShell(name, signal, run);
    return <div ref={overlay} className="absolute inset-0 z-40">
      {view.stalled !== undefined && <StoredRecoveryScopeV1 id={view.stalled.id}><StalledDocumentV1 locale={locale} id={view.stalled.id} name={view.stalled.name || documentLibraryTextV1(locale, "untitled")} /></StoredRecoveryScopeV1>}
      {ready === null
        ? <p role={unreadable ? "alert" : "status"} className="h-full w-full bg-background px-double py-double">{documentLibraryTextV1(locale, unreadable ? "failedList" : "loading")}</p>
        : <DocumentLibraryV1 library={ready.library} protect={ready.tab.protect} subscribePresence={ready.tab.subscribePresence} persistence={view.persistence ?? ready.persistence} locale={locale} activeId={host?.activeKey?.() ?? view.activeId} command={view.command} renameRequest={view.rename}
          onClose={view.activeId === null && host?.activeKey?.() == null ? undefined : () => {
            publish({ shown: false, command: undefined, rename: undefined });
            host?.restoreMenuFocus?.();
          }}
          open={async (entry, signal) => {
            if (entry.id === (host?.activeKey?.() ?? view.activeId)) return publish({ shown: false, command: undefined, rename: undefined });
            await opening(entry.name || documentLibraryTextV1(locale, "untitled"), signal, async (port, cancel, roleOf) => { await roleOf(entry.id); await openBrowserDocumentV1(port, entry, cancel); return entry.id; });
          }}
          openArchive={async (file) => {
            if (await host?.importArchive(file)) publish({ shown: false, command: undefined, rename: undefined });
          }}
          create={(signal) => opening(documentLibraryTextV1(locale, "untitled"), signal, (port, cancel) => {
            const schema = host?.primaryApp()?.io?.artifactSchema;
            if (!schema) throw new Error("browser-document.program-unavailable");
            return createBrowserDocumentV1(port, ready.library, schema, cancel);
          })} />}
    </div>;
  }

  type OpeningRun = (port: Parameters<typeof openBrowserDocumentV1>[0], signal: AbortSignal, roleOf: (id: string, forced?: BrowserDocumentRoleV1) => Promise<void>) => Promise<string>;

  const createdDocuments = createCreatedDocumentsV1();

  /** 🆕️ Opens a document a program of this page created and kept in the browser, the way the list opens one; `false` when
   * `documentId` names none. */
  async function openCreatedBrowserDocumentV1(documentId: string): Promise<boolean> {
    const { library } = await browserSession(), entries = await library.list();
    const open = async (key: string) => {
      const entry = entries.find((row) => row.id === key);
      if (!entry) return false;
      await openInShell(entry.name, new AbortController().signal, async (port, signal, roleOf) => {
        await roleOf(key);
        await openBrowserDocumentV1(port, entry, signal, { expectedDocumentId: documentId });
        return key;
      });
      return true;
    };
    if (await createdDocuments.open(documentId, open)) return true;
    const key = linkedBrowserDocumentKeyV1(documentId);
    return key !== null && open(key);
  }

  /** 🚚️ One opening through the shell: the role is fixed before the program starts, and the started program is remembered as the open document. */
  async function openInShell(name: string, signal: AbortSignal, run: OpeningRun, current?: () => boolean): Promise<void> {
    const checkCurrent = () => { if (current && !current()) throw new DOMException("Document selection changed", "AbortError"); };
    let claimed: string | null = null;
    let reservation: Awaited<ReturnType<typeof browserDocumentWritersV1.reserve>> | undefined;
    const bound = host, { store } = await browserSession();
    if (bound === null) throw new Error("browser-document.shell-retired");
    checkCurrent();
    const allowed = await choiceAfterOpeningV1(documentSwitchesV1, documentStartingV1);
    checkCurrent();
    if (!allowed) throw new Error("browser-document.still-opening");
    const signs = renewSignsV1(openingFaultV1("later"), START_WATCH_V1.switchCalm);
    openingStateV1.begin();
    const release = openingStateV1.hold(), switching = documentSwitchesV1.begin(name);
    const openingSignal = AbortSignal.any([signal, switching.signal]);
    const left = active?.receipt === undefined || state.activeId === null ? null : { document: active, id: state.activeId, role: active.role };
    try {
      await bound.transfer(name, openingSignal, async (task) => {
        let role: BrowserDocumentRoleV1 = "editor", document: ActiveDocument | null = null;
        const activeId = await run(
          { store, start: (schema) => startShellProgramV1(bound, schema, name, task, role, (started) => { document = started; }), writeInitial: async (id, archive, schema) => {
            const opened = document as ActiveDocument | null;
            if (opened === null || role !== "editor") throw new Error("browser-document.claim-lost");
            const claim = reservation?.claim;
            const epoch = claim?.role === "editor" ? claim.epoch : tab?.epoch(id);
            if (claimed === id && (epoch === undefined || tab?.epoch(id) !== epoch)) throw new Error("browser-document.claim-lost");
            return commitWithBrowserFilesV1(store, id, archive, { handle: opened.handle, app: opened.app, instanceId: opened.instanceId, signal: task.signal }, { schema, epoch });
          }, recovered: () => bound.notify?.(localizedLabelTextV1({ en: browserStoreTextV1("en", "recovered"), de: browserStoreTextV1("de", "recovered") }, globalThis.document?.documentElement.lang ?? "")) },
          task.signal,
          async (id, forced) => {
            claimed = id;
            if (forced !== undefined) { role = forced; return; }
            reservation = await browserDocumentWritersV1.reserve(id, task.signal);
            role = reservation.claim.role;
          },
        );
        shown(activeId, document);
        const opened = document as ActiveDocument | null;
        if (opened !== null) watchLaterOpeningV1(activeId, name, opened, signs);
        else openingStateV1.end();
      });
    } catch (error) {
      release();
      openingStateV1.end();
      if (error === discardCancelled) return;
      if (claimed !== null && !openingSignal.aborted && (drawingFailedToLoadV1(error) || await hasOpenedVersionV1(claimed)) && !openingSignal.aborted) publish({ shown: true, stalled: { id: claimed, name } });
      if (left !== null && left.document.receipt === undefined) queueMicrotask(() => void restoreLeftV1(left));
      throw error;
    } finally {
      release();
      switching.end();
      void reservation?.release();
    }
  }

  /** 📄️ The example a new document of this page already is, as the page's site declares it. */
  const bornExampleV1 = (): string | undefined => (typeof document === "undefined" ? undefined : siteDocumentExampleV1(readEmbeddedSiteV1(document)));

  /** 🧬️ The example the stored document was born from: `undefined` while unknown, `null` for none. */
  function useBrowserDocumentOriginV1(key: string | undefined): string | null | undefined {
    const [entry, setEntry] = React.useState<Readonly<{ key: string; origin: string | null }> | null>(null);
    React.useEffect(() => {
      if (key === undefined) return;
      let live = true, stop = (): void => {};
      void browserSession().then(({ library }) => {
        if (live) stop = observeBrowserDocumentNameV1(library, key, () => {}, origin => setEntry({ key, origin }));
      }, () => { if (live) setEntry(null); });
      return () => { live = false; stop(); };
    }, [key]);
    return entry && entry.key === key ? entry.origin : undefined;
  }

  const reopenV1 = async (id: string, role?: BrowserDocumentRoleV1, current?: () => boolean): Promise<boolean> => {
    const { library } = await browserSession(), entry = (await library.list()).find((row) => row.id === id);
    if (current && !current()) return false;
    if (entry === undefined) throw new Error("browser-document.entry-unavailable");
    try { await openInShell(entry.name, new AbortController().signal, async (port, signal, roleOf) => { await roleOf(id, role); await openBrowserDocumentV1(port, entry, signal); return id; }, current); }
    catch (error) { if (current && !current() && error instanceof DOMException && error.name === "AbortError") return false; throw error; }
    return true;
  };
  const reopen = (id: string, role: BrowserDocumentRoleV1): void => {
    void reopenV1(id, role).catch((error: unknown) => console.error("[os-shell] the document could not be reopened", error));
  };

  const pause = (milliseconds: number) => new Promise((resolve) => setTimeout(resolve, milliseconds));

  /** 🤝️ Stops input and hands over once every given input ran and everything is stored. An input that never finishes does not hold the document: after the budget the other tab gets the last stored state and this one says so; with something unstored the document stays here. */
  async function handOver(id: string): Promise<boolean> {
    if (id !== state.activeId) return true;
    const leaving = active;
    drainedHandover = null;
    publish({ handover: "giving" });
    const settled = await settleForHandoverV1({ quiesce: async () => host?.quiesce?.(), unsaved: () => state.unsaved === true, pause, now: Date.now, budget: 8_000 });
    if (state.handover !== "giving" || active !== leaving || state.activeId !== id) return false;
    if (settled === "unsaved") publish({ handover: undefined });
    if (settled === "cut") publish({ cut: true });
    if (settled === "settled" && active === leaving && state.activeId === id) drainedHandover = leaving;
    return settled !== "unsaved";
  }

  /** ⚡️ Another tab took the document by force: an unstored change stays on screen with a way to keep it. */
  function lost(id: string): void {
    if (id !== state.activeId) return;
    if (state.unsaved) publish({ handover: "lost" });
    else reopen(id, "viewer");
  }

  let pending: (ActiveDocument & Readonly<{ documentId: string; key: string; recovered: boolean; locale: string; releaseReservation(): Promise<void> }>) | null = null;

  /** 🚪️ [`startingCoverV1`] of a start of this page: its ways out use the store alone. */
  function coverStartV1(locale: string, saved: Readonly<{ id: string; name: string }> | null, schema: string, cancel: () => void): ReturnType<typeof startingCoverV1> {
    const titled = saved?.name || documentLibraryTextV1(locale, "untitled");
    return startingCoverV1({
      host: globalThis.document,
      locale,
      cancel,
      words: (word, values) => documentLibraryTextV1(locale, word, { name: titled, ...values }),
      named: Boolean(saved?.name),
      recovery: saved === null ? undefined : {
        previous: async () => {
          const selection = browserRecoverySelectionV1("previous", await (await browserSession()).store.previous(saved.id));
          if (selection === null) return "noPrevious";
          await openAsNewV1(saved.id, selection, documentLibraryTextV1(locale, "previousName", { name: titled }));
        },
        save: async () => ((await saveStoredV1(locale, saved.id, titled)) ? undefined : "savedWithoutImages"),
        fresh: async () => {
          const key = await (await browserSession()).library.create("", schema, bornExampleV1());
          if (rememberRecoveryIntentV1(() => globalThis.sessionStorage, key)) { writeLastDocumentV1(() => globalThis.localStorage, key, () => globalThis.sessionStorage); globalThis.location.reload(); }
          else await reopenV1(key);
        },
      },
    });
  }

  /** 🧭️ Decides the document before the first program starts: the last opened one, else a new one. The program is loaded with it before it is shown, so no unsaved drawing ever exists. `null` leaves the start to the shell, with the library over it. */
  async function shellBrowserStartupV1(enabled: boolean, handle: PluginWasmHandle, primary: AppDefinition, apps: readonly AppDefinition[], locale: string): Promise<Readonly<{ app: AppDefinition; instanceId: number }> | null> {
    const schema = primary.io?.artifactSchema;
    if (!enabled || !schema || !handle.loadAppDocumentArchive || !handle.readAppDocumentArchive) return null;
    starting = true;
    const controller = new AbortController(), { signal } = controller;
    const cancel = () => controller.abort();
    const untilCancelled = <T,>(start: () => Promise<T>, retire?: (value: T) => Promise<void>) => awaitBrowserOpeningPhaseV1(signal, start, retire);
    let writing: ReturnType<BrowserStoreV1["write"]> | undefined;
    let instanceId: number | null = null, opened: Readonly<{ id: string; name: string }> | null = null;
    let cover: ReturnType<typeof startingCoverV1> | undefined;
    let reservation: Awaited<ReturnType<typeof browserDocumentWritersV1.reserve>> | undefined;
    try {
      const { store, library } = await browserSession();
      const chosen = chooseStartupDocumentV1(await store.list(), takeRecoveryIntentV1(() => globalThis.sessionStorage) ?? readLastDocumentV1(() => globalThis.localStorage, () => globalThis.sessionStorage), schema);
      const key = chosen?.id ?? await library.create("", schema, bornExampleV1());
      opened = { id: key, name: chosen?.name ?? "" };
      publish({ openingId: key });
      openingStateV1.begin();
      cover = coverStartV1(locale, chosen, schema, cancel);
      reservation = await untilCancelled(() => browserDocumentWritersV1.reserve(key, signal), held => held.release());
      const { claim } = reservation, { role } = claim;
      const app = role === "editor" ? primary : apps.find((row) => row.io?.artifactSchema === schema && parseSurfaceAppId(row.id).role === "viewer");
      if (app === undefined) throw new Error("browser-document.open-elsewhere");
      const instance = await untilCancelled(() => handle.createApp(app.id, browserActorV1()), id => handle.destroyApp(id));
      instanceId = instance;
      signal.throwIfAborted();
      const stored = await untilCancelled(() => store.read(key));
      signal.throwIfAborted();
      const recovered = stored?.recovered === true;
      if (stored !== null) {
        await untilCancelled(() => handle.loadAppDocumentArchive!(instance, decodeDocumentArchiveBytes(stored.bytes), signal, cover?.progress));
        signal.throwIfAborted();
        noteLoadedArchiveV1(`${handle.pluginId}:${instanceId}`, stored.bytes);
      } else {
        const born = encodeDocumentArchiveBytes(await untilCancelled(() => handle.readAppDocumentArchive!(instance, signal)));
        signal.throwIfAborted();
        if (claim.role !== "editor") throw new Error("browser-document.claim-lost");
        const written = await untilCancelled(() => writing = commitWithBrowserFilesV1(store, key, born, { handle, app, instanceId: instance, signal }, { schema, epoch: claim.epoch }));
        signal.throwIfAborted();
        if (!written.ok) throw new Error(`browser-document.not-stored: ${written.reason}`);
        noteLoadedArchiveV1(`${handle.pluginId}:${instanceId}`, born, false);
      }
      const documentId = (await untilCancelled(() => handle.readAppDocumentIdentity(instance))).parent_document_id;
      signal.throwIfAborted();
      if (documentId === null) throw new Error("browser-document.identity-unavailable");
      await untilCancelled(() => keptWindowConfigsV1.restore(handle, instance, documentId, signal));
      signal.throwIfAborted();
      pending = { handle, app, instanceId, documentId, key, role, recovered, locale, revision: stored?.revision, releaseReservation: reservation.release };
      const bound = new Promise<void>((resolve) => { boundStart = resolve; });
      const signs = renewSignsV1(openingFaultV1("start"));
      watchThisOpeningV1(key, `${handle.pluginId}:${instanceId}`, chosen?.name ?? "", bound, signs.presented, signs);
      return { app, instanceId };
    } catch (error) {
      starting = false;
      openingStateV1.end();
      if (!signal.aborted) console.error("[os-shell] no stored document could be started", error);
      if (instanceId !== null) void handle.destroyApp(instanceId).catch(() => {});
      if (reservation !== undefined) {
        const { release } = reservation;
        void (writing === undefined ? release() : writing.then(release, release));
      }
      if (signal.aborted) {
        publish({ shown: true, ...(state.openingId === opened?.id ? { openingId: undefined } : {}) });
        return null;
      }
      if (error instanceof BrowserCustodyUnavailableV1 || await browserSession().then(() => false, () => true)) return startUnstoredV1(handle, primary);
      const rescue = opened !== null && (drawingFailedToLoadV1(error) || await hasOpenedVersionV1(opened.id));
      publish({ shown: true, stalled: rescue ? opened ?? undefined : undefined });
      return null;
    } finally {
      cover?.();
    }
  }

  /** 🚱️ A browser that keeps nothing still draws: the document lives in this page only, says so for as long as it is open, and can be saved as a file. */
  async function startUnstoredV1(handle: PluginWasmHandle, primary: AppDefinition): Promise<Readonly<{ app: AppDefinition; instanceId: number }>> {
    const instanceId = await handle.createApp(primary.id);
    active = { handle, app: primary, instanceId, role: "editor" };
    publish({ shown: false, unstored: true });
    return { app: primary, instanceId };
  }

  /** 🧺️ The copy kept last, so one content is kept once. */
  const lastRecovered: { drawn?: Uint8Array } = {};

  /** 🛟️ [`keepUnmergedV1`] of this page: what was drawn becomes a drawing of its own in the library. */
  function recoverBrowserDocumentV1(port: Readonly<{ schema: string; locale: string; stored: Uint8Array; handle: PluginWasmHandle; app: AppDefinition; instanceId: number; signal: AbortSignal; current(): boolean; program(): Promise<Uint8Array>; tell(sentence: string): void }>): Promise<(() => void) | null> {
    return keepUnmergedV1({
      stored: port.stored,
      patience: 8_000,
      last: lastRecovered,
      signal: port.signal,
      current: port.current,
      program: port.program,
      cover: () => {
        if (documentSwitchesV1.current() !== null) return () => {};
        const covering = documentSwitchesV1.begin("", "covering");
        return () => covering.end();
      },
      quiesce: async () => host?.quiesce?.(),
      keep: async (drawn) => {
        const { store, library } = await browserSession(), name = documentLibraryTextV1(port.locale, "recovered", { time: new Date().toLocaleString(port.locale) });
        await storeRecoveredV1({
          create: () => library.create(name, port.schema),
          references: async () => [],
          current: port.current,
          write: (key) => commitWithBrowserFilesV1(store, key, drawn, port, { schema: port.schema, current: port.current }),
          discard: async (key) => { await library.remove(key); await library.purge(key); },
        });
        return name;
      },
      told: (name) => port.tell(documentLibraryTextV1(port.locale, "recoveredNote", { name })),
      failed: () => port.tell(documentLibraryTextV1(port.locale, "recoveryFailed")),
    });
  }

  /** 🌱️ The way out of a full history, offered with its warning and its refusal; `undefined` where nothing is kept in this browser. */
  function freshHistoryOfferV1(locale: string): Readonly<{ label: string; run(): void }> | undefined {
    return host === null || state.activeId === null || state.viewer ? undefined : { label: documentLibraryTextV1(locale, "freshHistory"), run: () => startFreshHistoryV1(locale) };
  }

  /** 🌱️ [`freshHistoryV1`] of the shown drawing of this page; a failure is said and changes nothing. */
  function startFreshHistoryV1(locale: string): void {
    const id = state.activeId, document = active;
    if (host === null || id === null || document === null || document.role !== "editor" || !document.handle.exportAppMedia) return;
    const signal = new AbortController().signal;
    const choice = documentSwitchesV1.choiceMark();
    const originCurrent = () => active === document && state.activeId === id && host?.currentProgram(document.handle, document.app, document.instanceId) === true;
    const current = () => !choice.running && documentSwitchesV1.choiceMark().made === choice.made && originCurrent();
    void (async () => {
      const { store, library } = await browserSession(), entry = (await library.list()).find((row) => row.id === id);
      if (entry === undefined) throw new Error("browser-document.entry-unavailable");
      const name = documentLibraryTextV1(locale, "freshName", { name: entry.name || documentLibraryTextV1(locale, "untitled") });
      await freshHistoryV1({
        current,
        fresh: async () => {
          const media = await document.handle.exportAppMedia!(document.instanceId, "fresh-history"), data = media === null ? "" : new TextDecoder().decode(media.data);
          if (!data.startsWith("pk:")) throw new Error("browser-document.fresh-history-unavailable");
          return Uint8Array.from(atob(data.slice(3)), (character) => character.charCodeAt(0));
        },
        references: () => store.references(id),
        keep: async (archive, references) => {
          return storeHeldDocumentV1({
            create: () => library.create(name, entry.schema),
            hold: async () => [],
            write: (key) => commitWithBrowserFilesV1(store, key, archive, { handle: document.handle, app: host!.primaryApp()!, instanceId: document.instanceId, signal }, { schema: entry.schema, additional: references }),
            discard: (key) => library.remove(key),
          });
        },
        open: (key, assertCurrent) => {
          assertCurrent();
          return openInShell(name, signal, async (port, cancel, roleOf) => {
            const kept = (await library.list()).find((row) => row.id === key);
            if (!kept) throw new Error("browser-document.entry-unavailable");
            await roleOf(key);
            cancel.throwIfAborted();
            if (!originCurrent()) throw new Error("fresh-history.source-retired");
            await openBrowserDocumentV1(port, kept, cancel);
            return key;
          }, current);
        },
        discard: async (key) => { await library.remove(key); await library.purge(key); },
      });
      host?.notify?.(documentLibraryTextV1(locale, "freshDone", { name }));
    })().catch((error: unknown) => {
      console.error("[os-shell] no fresh history could be started", error);
      host?.notify?.(documentLibraryTextV1(locale, "freshFailed"));
    });
  }

  const missingFilesTold = new Set<string>();
  /** 🕳️ Says once per file that a document names one this device does not hold; the document is stored all the same. */
  const tellMissingFileV1 = (hash: string): void => {
    if (missingFilesTold.has(hash)) return;
    missingFilesTold.add(hash);
    console.warn(`[os-shell] a listed file is not on this device: ${hash}`);
    host?.notify?.(documentLibraryTextV1(globalThis.document?.documentElement.lang ?? "", "missingFile"));
  };

  async function commitWithBrowserFilesV1(store: BrowserStoreV1, key: string, archive: Uint8Array, port: BrowserByteCapturePortV1, options: Readonly<{ schema?: string; epoch?: number; additional?: readonly string[]; previous?: string; current?(): boolean }> = {}): ReturnType<BrowserStoreV1["write"]> {
    return commitBrowserArchiveV1({ store, locks: globalThis.navigator?.locks, id: key, archive, blobs: archiveByteFileStoreV1(), signal: port.signal, schema: options.schema, epoch: options.epoch, current: options.current, missing: tellMissingFileV1, prepare: async () => ({ lines: await archiveByteFileLinesV1(port.handle, port.app, port.instanceId, decodeDocumentArchiveBytes(archive), port.signal), additional: options.previous === undefined ? options.additional : [...(options.additional ?? []), ...await store.references(options.previous)], source: port.source }) });
  }

  /** 🧬️ The byte files of the drawing a load made out of drawing `replaced`: every one `replaced` ever stored, which the way
   * back to it still names, and those the loaded content names. That content brings no history of its own, so the program is
   * not asked for its whole history, which it cannot tell once a load is recorded in it. */
  /** 🆕️ A document a program's own command created, kept in this browser through the same binding the library opens with. */
  async function keepInBrowserV1<T>(port: Readonly<{ handle: PluginWasmHandle; app: AppDefinition; instanceId: number; name: string; schema: string; origin?: string; previous?: string; signal: AbortSignal; source?: BrowserArchiveBlobSourceV1; current(): boolean; identity(): Promise<string | null>; archive(): Promise<Uint8Array>; attach(documentId: string, binding: Extract<PersistenceBinding, { kind: "browser" }>): Promise<T | null>; close(receipt: T): Promise<void> }>): Promise<T> {
    const { store, library } = await browserSession(), key = await library.create(port.name, port.schema, port.origin);
    let receipt: T | null = null, binding: Extract<PersistenceBinding, { kind: "browser" }> | undefined;
    const check = (): void => { port.signal.throwIfAborted(); if (!port.current()) throw new Error("browser-document.program-retired"); };
    try {
      check();
      const archive = await port.archive();
      check();
      const written = await commitWithBrowserFilesV1(store, key, archive, port, { schema: port.schema, previous: port.previous, current: port.current });
      if (!written.ok) throw new Error(`browser-document.not-stored: ${written.reason}`);
      check();
      const documentId = await port.identity();
      if (documentId === null) throw new Error("browser-document.identity-unavailable");
      receipt = await browserDocumentWritersV1.open(key, { handle: port.handle, instanceId: port.instanceId }, port.signal, next => { binding = next; return port.attach(documentId, next); });
      if (receipt === null) throw new Error("browser-document.attachment-refused");
      check();
      createdDocuments.keep(documentId, key);
      return receipt;
    } catch (error) {
      const failures: unknown[] = [];
      for (const rollback of [() => receipt === null ? Promise.resolve() : port.close(receipt), () => binding === undefined ? Promise.resolve() : browserDocumentWritersV1.release(binding), () => library.remove(key), () => library.purge(key)]) {
        try { await rollback(); } catch (failure) { failures.push(failure); }
      }
      if (failures.length) throw new AggregateError([error, ...failures], "browser-document.rollback-failed");
      throw error;
    }
  }

  /** 📥️ Keeps a program an imported document file brought in as a stored document of its own, stored before `publish` shows it. */
  async function keepImportedProgramV1(handle: PluginWasmHandle, app: AppDefinition, instanceId: number, name: string, signal: AbortSignal, source: BrowserArchiveBlobSourceV1 | undefined, publish: () => Promise<boolean>): Promise<string | null> {
    const bound = host, schema = app.io?.artifactSchema;
    if (bound === null || !schema || !handle.readAppDocumentArchive) {
      await publish();
      return null;
    }
    const { store, library } = await browserSession(), port = { handle, app, instanceId, signal, source };
    let binding: Extract<PersistenceBinding, { kind: "browser" }> | undefined;
    openingStateV1.begin();
    try {
      const key = await storeImportedDocumentV1({
        list: () => library.list(),
        create: (free) => library.create(free, schema),
        archive: async () => encodeDocumentArchiveBytes(await handle.readAppDocumentArchive!(instanceId, signal)),
        references: async () => [],
        write: (kept, archive) => commitWithBrowserFilesV1(store, kept, archive, port, { schema }),
        publish,
        discard: async (kept) => { await library.remove(kept); await library.purge(kept); },
      }, name);
      const documentId = (await handle.readAppDocumentIdentity(instanceId)).parent_document_id;
      if (documentId === null) throw new Error("browser-document.identity-unavailable");
      await keptWindowConfigsV1.restore(handle, instanceId, documentId);
      const receipt = await browserDocumentWritersV1.open(key, { handle, instanceId }, signal, (next) => { binding = next; return bound.attach(handle, app, instanceId, documentId, key, next); });
      if (receipt === null) throw new Error("browser-document.attachment-refused");
      createdDocuments.keep(documentId, key);
      const opened: ActiveDocument = { handle, app, instanceId, role: "editor", receipt };
      shown(key, opened);
      watchLaterOpeningV1(key, name, opened, renewSignsV1(openingFaultV1("later"), START_WATCH_V1.switchCalm));
      return key;
    } catch (error) {
      openingStateV1.end();
      if (binding !== undefined) await browserDocumentWritersV1.release(binding);
      throw error;
    }
  }

  /** 📎️ Verifies the captured archive and keeps it under one atomic browser library publication. */
  async function keepVerifiedImportedProgramV1(handle: PluginWasmHandle, app: AppDefinition, instanceId: number, name: string, signal: AbortSignal, verifyArchive: (archive: Uint8Array) => Promise<void>, verifyPublication?: () => Promise<void>): Promise<string> {
    const schema = app.io?.artifactSchema;
    if (!schema || !handle.readAppDocumentArchive) throw new Error("browser-document.archive-port-unavailable");
    signal.throwIfAborted();
    const identity = await handle.readAppDocumentIdentity(instanceId), documentId = identity.parent_document_id;
    signal.throwIfAborted();
    if (documentId === null || identity.app_instance_id !== instanceId) throw new Error("browser-document.identity-unavailable");
    const { library } = await browserSession();
    const title = name === "" ? name : freeDocumentNameV1(name, await library.list());
    const archive = encodeDocumentArchiveBytes(await handle.readAppDocumentArchive(instanceId, signal));
    signal.throwIfAborted();
    return library.keepLinkedArchive(title, schema, documentId, archive, async (id, custody) => {
      await verifyArchive(archive);
      signal.throwIfAborted();
      const lines = await archiveByteFileLinesV1(handle, app, instanceId, decodeDocumentArchiveBytes(archive), signal);
      const current = await handle.readAppDocumentIdentity(instanceId);
      signal.throwIfAborted();
      if (current.parent_document_id !== documentId || current.app_instance_id !== instanceId || current.base_revision !== identity.base_revision) throw new Error("browser-document.identity-mismatch");
      return keepBrowserImagesV1(archiveByteFileStoreV1(), id, lines, signal, undefined, undefined, tellMissingFileV1, custody);
    }, signal, verifyPublication);
  }

  /** 💽️ Stores the open document as it is right now, over whatever its own writes have stored by then. */
  async function storePresentV1(store: BrowserStoreV1, id: string, present: Uint8Array, port: BrowserByteCapturePortV1): Promise<void> {
    const epoch = tab?.epoch(id);
    if (epoch === undefined) throw new Error("browser-document.claim-lost");
    const written = await commitWithBrowserFilesV1(store, id, present, port, { epoch });
    if (!written.ok) throw new Error(`browser-document.not-stored: ${written.reason}`);
  }

  let replacing: Promise<unknown> = Promise.resolve();

  /** 🔁️ Runs a load that replaces the content of the shown document, without losing that document: it is stored as it is,
   * released, and what the load brought in is kept as a document of its own. A refused load leaves the old one open. */
  function replaceBrowserDocumentV1<T>(name: string, load: () => Promise<T>, applied: (outcome: T) => boolean, about: Readonly<{ origin?: string; locale: string }>): Promise<T> {
    const next = replacing.catch(() => undefined).then(async () => {
      openingStateV1.begin();
      const release = openingStateV1.hold();
      try {
        const outcome = await replaceShownDocumentV1(name, load, applied, about);
        release();
        if (!applied(outcome)) openingStateV1.end();
        return outcome;
      } catch (error) {
        release();
        openingStateV1.end();
        throw error;
      }
    });
    replacing = next;
    return next;
  }

  /** 🚪️ [`leaveDocumentV1`] of the shown library document: stored under its own entry, or kept as a new one where this tab lost its claim. */
  const discardCancelled = new DocumentSwitchDiscardCancelledV1("document-switch.discard-cancelled");

  async function leaveShownV1(bound: ShellDocumentHostV1, id: string, document: Readonly<{ handle: PluginWasmHandle; app: AppDefinition; instanceId: number }>, locale: string) {
    const { handle, app, instanceId } = document, schema = app.io!.artifactSchema!, signal = new AbortController().signal;
    const { store, library } = await browserSession();
    let copied = false;
    const left = await leaveDocumentV1({
      quiesce: async () => {
        const settled = await bound.quiesce?.();
        if (settled === false) host?.notify?.(documentLibraryTextV1(locale, "stillWorking"));
        return settled;
      },
      archive: async () => encodeDocumentArchiveBytes(await handle.readAppDocumentArchive!(instanceId, signal)),
      claimed: () => tab?.epoch(id) !== undefined,
      store: async (bytes) => {
        if (storageLimitV1.storable(handle, instanceId, bytes)) await storePresentV1(store, id, bytes, { handle, app, instanceId, signal });
        else if (!window.confirm(storageLimitTextV1(locale, "revertAsk"))) throw discardCancelled;
      },
      keepCopy: async (bytes) => {
        const copy = documentLibraryTextV1(locale, "recovered", { time: new Date().toLocaleString(locale) });
        await storeHeldDocumentV1({
          create: () => library.create(copy, schema),
          hold: async () => [],
          write: (key) => commitWithBrowserFilesV1(store, key, bytes, { handle, app, instanceId, signal }, { schema }),
          discard: (key) => library.remove(key),
        });
        copied = true;
        host?.notify?.(documentLibraryTextV1(locale, "recoveredNote", { name: copy }));
      },
      entry: async () => (await library.list()).find((entry) => entry.id === id),
      revision: async () => (await store.read(id))?.revision,
      changes: async () => {
        const history = await handle.readHistory(instanceId);
        return documentChangeCountV1({ editCount: history.editCount ?? 0, entries: Object.fromEntries((history.upserts ?? []).map((entry, index) => [String(index), entry])) });
      },
    });
    return { ...left, copied };
  }

  /** 👯️ Copies of one document carry one document id, and a tab holds one session per id: before the entry `key` is attached,
   * the shown program of its twin is left like any other document and given up, so that retiring it keeps nothing. */
  async function takeLeaveOfTwinV1(bound: ShellDocumentHostV1, handle: PluginWasmHandle, instanceId: number, documentId: string, key: string, signal: AbortSignal): Promise<void> {
    signal.throwIfAborted();
    const shownNow = active, id = state.activeId, receipt = shownNow?.receipt;
    if (shownNow === null || id === null || receipt === undefined || (shownNow.handle === handle && shownNow.instanceId === instanceId) || bound.instance?.() !== shownNow.instanceId) return;
    const shownDocumentId = (await shownNow.handle.readAppDocumentIdentity(shownNow.instanceId)).parent_document_id;
    signal.throwIfAborted();
    if (shownDocumentId !== documentId) return;
    const cleanRelease = drainedHandover === shownNow && state.handover === "giving" && state.unsaved !== true && tab?.epoch(id) === undefined;
    if (!cleanRelease && !(detachedCopy?.document === shownNow && detachedCopy.source === id && detachedCopy.copy === key) && shownNow.role === "editor" && shownNow.app.io?.artifactSchema && shownNow.handle.readAppDocumentArchive) {
      const locale = globalThis.document?.documentElement.lang || "en";
      await leaveShownV1(bound, id, shownNow, locale);
    }
    signal.throwIfAborted();
    if (drainedHandover === shownNow) drainedHandover = null;
    abandonProgramContentV1(shownNow.handle, shownNow.instanceId);
    shownNow.receipt = undefined;
    bound.close(receipt);
  }

  type LeftDocument = Readonly<{ document: ActiveDocument; id: string; role: BrowserDocumentRoleV1 }>;

  /** 🩹️ An opening failed after the shown twin was given up: it is reopened, else its program is attached again, else what is on screen is kept, the way [`storeShownV1`] does. */
  function restoreLeftV1(left: LeftDocument): Promise<void> {
    const { document, id, role } = left;
    return storeShownV1(globalThis.document?.documentElement.lang || "en", [
      async () => { await reopenV1(id, role); },
      async () => {
        const bound = host, documentId = (await document.handle.readAppDocumentIdentity(document.instanceId)).parent_document_id;
        if (bound === null || documentId === null || bound.instance?.() !== document.instanceId) throw new Error("browser-document.program-unavailable");
        const receipt = await attachBrowserProgramV1(bound, document.handle, document.app, document.instanceId, documentId, id, role, new AbortController().signal);
        if (receipt === null) throw new Error("browser-document.attachment-refused");
        reclaimProgramContentV1(document.handle, document.instanceId);
        shown(id, { ...document, receipt });
      },
    ]);
  }

  async function replaceShownDocumentV1<T>(name: string, load: () => Promise<T>, applied: (outcome: T) => boolean, about: Readonly<{ origin?: string; locale: string }>): Promise<T> {
    const bound = host, id = state.activeId, document = active, app = bound?.primaryApp() ?? null, schema = app?.io?.artifactSchema;
    const receipt = document?.receipt;
    if (bound === null || id === null || document === null || document.role !== "editor" || receipt === undefined || app === null || !schema || bound.instance?.() !== document.instanceId || !document.handle.readAppDocumentArchive) {
      const instance = bound?.instance?.() ?? null;
      try {
        if (bound === null || document === null || document.role !== "editor" || app === null || !schema || instance === null || !document.handle.readAppDocumentArchive) return await load();
        const { handle } = document, signal = new AbortController().signal;
        const keep = async (called: string): Promise<void> => {
          let key = "";
          const kept = await keepInBrowserV1({ handle, app, instanceId: instance, name: called, schema, signal, current: () => host?.currentProgram(handle, app, instance) === true, identity: async () => (await handle.readAppDocumentIdentity(instance)).parent_document_id, archive: async () => encodeDocumentArchiveBytes(await handle.readAppDocumentArchive!(instance, signal)), attach: (documentId, binding) => { key = binding.key!; return bound.attach(handle, app, instance, documentId, key, binding); }, close: async (value) => bound.close(value) });
          shown(key, { handle, app, instanceId: instance, role: "editor", receipt: kept });
        };
        return await replaceUnattachedV1({
          keepPresent: () => keep(documentLibraryTextV1(about.locale, "recovered", { time: new Date().toLocaleString(about.locale) })),
          load,
          applied,
          keepLoaded: () => keep(name),
          tell: () => void storeShownV1(about.locale).then(() => host?.notify?.(documentLibraryTextV1(about.locale, "recoveryFailed"))),
        });
      } finally {
        openingStateV1.end();
      }
    }
    const { handle, instanceId } = document, signal = new AbortController().signal;
    const identity = async () => (await handle.readAppDocumentIdentity(instanceId)).parent_document_id;
    const archive = async () => encodeDocumentArchiveBytes(await handle.readAppDocumentArchive!(instanceId, signal));
    const previous = await identity();
    if (previous === null) throw new Error("browser-document.identity-unavailable");
    const { library } = await browserSession();
    const { before, copied } = await leaveShownV1(bound, id, { handle, app, instanceId }, about.locale);
    const rebind = async (): Promise<void> => {
      document.receipt = await attachBrowserProgramV1(bound, handle, app, instanceId, previous, id, "editor", signal) ?? undefined;
      if (document.receipt === undefined) throw new Error("browser-document.attachment-refused");
    };
    const binding = browserDocumentWritersV1.binding(id, { handle, instanceId });
    return await switchShownV1({
      close: async () => {
        bound.close(receipt);
        document.receipt = undefined;
        await browserDocumentWritersV1.release(binding);
      },
      load,
      applied,
      rebind,
      recover: (loaded) => storeShownV1(about.locale, loaded ? [] : [rebind]),
      keep: async () => {
        let key = "";
        const receipt = await keepInBrowserV1({ handle, app, instanceId, name, schema, origin: about.origin, previous: id, signal, current: () => host?.currentProgram(handle, app, instanceId) === true, identity, archive, attach: (documentId, binding) => { key = binding.key!; return bound.attach(handle, app, instanceId, documentId, key, binding); }, close: async value => bound.close(value) });
        const opened: ActiveDocument = { handle, app, instanceId, role: "editor", receipt };
        shown(key, opened);
        watchLaterOpeningV1(key, name, opened, renewSignsV1(openingFaultV1("later"), START_WATCH_V1.switchCalm));
        const settled = await settlePreviousDocumentV1(before, async (gone) => { await library.remove(gone); await library.purge(gone); });
        if (settled.kept && !copied) host?.notify?.(documentLibraryTextV1(about.locale, "kept", { name: before.entry?.name || documentLibraryTextV1(about.locale, "untitled") }), { label: documentLibraryTextV1(about.locale, "back"), available: () => state.activeId === key, run: () => reopen(id, "editor") });
      },
    });
  }

  /** 🩹️ Stores the shown program after a step failed: by the ways given (back onto its old entry), else as an entry of its own. */
  async function storeShownV1(locale: string, ways: readonly (() => Promise<void>)[] = []): Promise<void> {
    const bound = host, app = bound?.primaryApp() ?? null, schema = app?.io?.artifactSchema;
    const handle = bound?.programs().find((program) => program.app.id === app?.id)?.handle;
    const own = async (): Promise<void> => {
      const instanceId = bound?.instance?.() ?? null;
      if (bound === null || app === null || !schema || !handle?.readAppDocumentArchive || instanceId === null) throw new Error("browser-document.program-unavailable");
      const signal = new AbortController().signal, name = documentLibraryTextV1(locale, "recovered", { time: new Date().toLocaleString(locale) });
      let key = "";
      const receipt = await keepInBrowserV1({ handle, app, instanceId, name, schema, signal, current: () => host?.currentProgram(handle, app, instanceId) === true, identity: async () => (await handle.readAppDocumentIdentity(instanceId)).parent_document_id, archive: async () => encodeDocumentArchiveBytes(await handle.readAppDocumentArchive!(instanceId, signal)), attach: (documentId, binding) => { key = binding.key!; return bound.attach(handle, app, instanceId, documentId, key, binding); }, close: async (value) => bound.close(value) });
      shown(key, { handle, app, instanceId, role: "editor", receipt });
    };
    await storeShownAgainV1({
      ways: [...ways, own],
      wait: (milliseconds) => new Promise((resolve) => setTimeout(resolve, milliseconds)),
      alive: () => host !== null,
      failing: (retryStore) => publish({ retryStore }),
      recovered: () => publish({ retryStore: undefined }),
    });
  }

  /** 🫥️ The switch cover over the canvas, unless another view of this binding already lies there. */
  function ShellDocumentSwitchCoverV1({ locale }: Readonly<{ locale: string }>): React.ReactElement {
    const view = React.useSyncExternalStore(documentLibraryViewV1.subscribe, documentLibraryViewV1.snapshot, documentLibraryViewV1.snapshot);
    return <><StuckProgramCoverV1 locale={locale} unsaved={view.unsaved === true} actorId={active === null ? null : `${active.handle.pluginId}#${active.instanceId}`} /><BusySignV1 locale={locale} /><DocumentSwitchCoverV1 switches={documentSwitchesV1} opening={openingStateV1} locale={locale} giveUp={() => documentLibraryViewV1.show()} covered={view.shown || view.handover === "giving" || view.handover === "lost"} late={(view.activeId ?? view.openingId) === undefined ? undefined : <StoredRecoveryScopeV1 id={(view.activeId ?? view.openingId)!}><StalledDocumentV1 locale={locale} id={(view.activeId ?? view.openingId)!} name={documentLibraryTextV1(locale, "untitled")} sentence="takesLong" /></StoredRecoveryScopeV1>} /></>;
  }

  const takeOver = (): Promise<void> => takeOverSelectedDocumentV1({
    current: () => host?.activeKey?.() ?? state.activeId,
    tab: browserDocumentTabV1,
    releaseUnused: (tab, id, epoch) => browserDocumentWritersV1.releaseIfUnused(tab, id, epoch),
    reopen: (id, current) => reopenV1(id, "editor", current),
    busy: () => publish({ handover: "busy" }),
    failed: (error) => console.error("[os-shell] the document could not be taken over", error),
  });

  /** 📄️ The open document as it is right now, stored or not, as the bytes of a file. */
  async function detachedPresentFile(locale: string, strict: boolean): Promise<Readonly<{ name: string; bytes: Uint8Array; incomplete?: boolean }>> {
    const shown = active, id = state.activeId;
    if (!shown?.handle.readAppDocumentArchive || !shown.app.io?.artifactSchema || id === null) throw new Error("browser-document.program-unavailable");
    const current = () => { if (active !== shown || state.activeId !== id || state.handover !== "lost") throw new Error("browser-document.changed"); };
    const signal = new AbortController().signal;
    const name = (await (await browserSession()).library.list()).find(row => row.id === id)?.name || documentLibraryTextV1(locale, "untitled");
    current();
    const archive = encodeDocumentArchiveBytes(await shown.handle.readAppDocumentArchive(shown.instanceId, signal));
    current();
    const blobs = archiveByteFileStoreV1(), lines = await archiveByteFileLinesV1(shown.handle, shown.app, shown.instanceId, decodeDocumentArchiveBytes(archive), signal);
    current();
    let incomplete = false;
    return withTemporaryBrowserImagesV1(blobs, lines, signal, async held => {
      const parts = await Promise.all(held.map(async hash => { const part = await blobs.get(hash); if (!part) throw new Error("browser-document.reference-unavailable"); return part; }));
      const bytes = await documentFileV1({ name, schema: shown.app.io!.artifactSchema! }, archive, parts);
      current();
      return { name, bytes, incomplete };
    }, strict ? undefined : () => { incomplete = true; });
  }

  async function presentFile(locale: string, strict = false): Promise<Readonly<{ name: string; bytes: Uint8Array; incomplete?: boolean }>> {
    if (state.handover === "lost") return detachedPresentFile(locale, strict);
    if (state.unstored) {
      const shown = active;
      if (!shown?.handle.readAppDocumentArchive || !shown.app.io?.artifactSchema) throw new Error("browser-document.program-unavailable");
      const signal = new AbortController().signal, name = documentLibraryTextV1(locale, "untitled"), schema = shown.app.io.artifactSchema;
      const archive = encodeDocumentArchiveBytes(await shown.handle.readAppDocumentArchive(shown.instanceId, signal));
      const blobs = archiveByteFileStoreV1(), lines = await archiveByteFileLinesV1(shown.handle, shown.app, shown.instanceId, decodeDocumentArchiveBytes(archive), signal);
      let incomplete = false;
      return withTemporaryBrowserImagesV1(blobs, lines, signal, async (held) => {
        const parts = await Promise.all(held.map(async (hash) => (await blobs.get(hash))!));
        return { name, bytes: await documentFileV1({ name, schema }, archive, parts), incomplete };
      }, () => { incomplete = true; });
    }
    const { store, library, references } = await browserSession(), id = host?.activeKey?.() ?? state.activeId;
    if (id === null) throw new Error("browser-document.not-open");
    const entry = await library.list().then((rows) => rows.find((row) => row.id === id), () => undefined);
    const name = entry?.name || documentLibraryTextV1(locale, "untitled");
    const shown = state.activeId !== id
      ? await (host?.readArchive?.(id, new AbortController().signal) ?? Promise.reject(new Error("browser-document.archive-unavailable")))
      : active === null || active.role === "viewer" || !active.handle.readAppDocumentArchive ? undefined : encodeDocumentArchiveBytes(await active.handle.readAppDocumentArchive(active.instanceId, new AbortController().signal));
    let running: readonly string[] = [];
    if (state.activeId === id && active !== null && shown !== undefined) {
      const signal = new AbortController().signal, epoch = tab?.epoch(id);
      if (epoch === undefined) throw new Error("browser-document.claim-lost");
      const lines = await archiveByteFileLinesV1(active.handle, active.app, active.instanceId, decodeDocumentArchiveBytes(shown), signal);
      running = await createBrowserArchiveLaneV1(async () => store, undefined, globalThis.navigator?.locks).withWriterCustody(id, epoch, ({ custody }) => keepBrowserImagesV1(archiveByteFileStoreV1(), id, lines, signal, undefined, undefined, tellMissingFileV1, custody));
    }
    const present = shown === undefined || beyondStorageV1(shown) ? undefined : { archive: shown, references: [...references(id), ...running], name, schema: entry?.schema ?? "" };
    return { name, bytes: await library.file(id, present) };
  }

  let copyingDetached = false;
  const openCopy = async (locale: string): Promise<void> => {
    if (copyingDetached) return;
    copyingDetached = true;
    let copy: string | null = null;
    try {
      const shown = active, source = state.activeId, lost = state.handover === "lost";
      const current = () => { if (lost && (shown === null || source === null || active !== shown || state.activeId !== source || state.handover !== "lost")) throw new Error("browser-document.changed"); };
      const { library } = await browserSession(), file = await presentFile(locale, true);
      current();
      copy = await library.open(file.bytes);
      current();
      const entry = (await library.list()).find((row) => row.id === copy);
      current();
      if (!entry) throw new Error("browser-document.entry-unavailable");
      if (lost && shown !== null && source !== null) detachedCopy = { document: shown, source, copy };
      const key = copy;
      await openInShell(entry.name, new AbortController().signal, async (port, signal, roleOf) => { await roleOf(key); await openBrowserDocumentV1(port, entry, signal); return key; });
    } finally {
      if (detachedCopy?.copy === copy) detachedCopy = null;
      copyingDetached = false;
    }
  };

  /** 💾️ The top-bar cell of a shell that keeps its documents in the browser: the save state once a document is open. */
  function ShellDocumentSaveStateV1({ locale, status, following }: Readonly<{ locale: string; status?: ArtifactSyncStatus | null; following?: boolean }>): React.ReactElement | null {
    const view = React.useSyncExternalStore(documentLibraryViewV1.subscribe, documentLibraryViewV1.snapshot, documentLibraryViewV1.snapshot);
    const saved = status === undefined ? undefined : deriveSavedStateV1(status);
    const failure = view.unstored ? { code: "browser-unavailable" } : view.retryStore ? { code: "write-not-confirmed" } : status?.writeFailure ?? view.failure;
    const entry = host !== null && (view.unstored === true || host.activeKey?.() != null);
    const truth = browserSaveTruthV1({ entry: entry, store: saved?.kind ?? "unknown", settled: view.unsaved });
    const present = host !== null && !(view.activeId === null && host.activeKey?.() == null && !view.unstored);
    useBeforeUnloadGuardV1(leaveAsksV1(present ? saveStateNameV1({ ...truth, failure, handover: view.handover, viewer: following ?? view.viewer, cut: view.cut }) : null));
    if (!present || view.shown) return null;
    const save = async (): Promise<void> => {
      const shown = active;
      const kind = { description: documentLibraryTextV1(locale, "title"), mime: BROWSER_DOCUMENT_FILE_V1.mime, extension: BROWSER_DOCUMENT_FILE_V1.extension as `.${string}` };
      let incomplete: boolean | undefined, saved: boolean;
      if (state.handover === "lost") {
        const id = state.activeId;
        const suggested = documentLibraryTextV1(locale, "recovered", { time: new Date().toISOString().slice(0, 10) });
        saved = await savePreparedBrowserFileV1(window, suggested, async () => {
          if (active !== shown || state.activeId !== id || state.handover !== "lost") throw new Error("browser-document.changed");
          const file = await detachedPresentFile(locale, false);
          incomplete = file.incomplete;
          return file.bytes;
        }, kind);
      } else {
        const file = await presentFile(locale);
        incomplete = file.incomplete;
        saved = await saveBrowserFileV1(window, file.name, file.bytes, kind);
      }
      if (saved && incomplete && active === shown) host?.notify?.(documentLibraryTextV1(locale, "savedWithoutImages"));
    };
    const failed = (doing: string) => (error: unknown) => console.error(`[os-shell] ${doing} failed`, error);
    const storedId = view.unstored ? null : host?.activeKey?.() ?? view.activeId;
    const saveStored = storedId == null ? undefined : () => {
      if (state.unstored || (host?.activeKey?.() ?? state.activeId) !== storedId) return Promise.reject(new Error("browser-document.changed"));
      return saveStoredV1(locale, storedId, documentLibraryTextV1(locale, "untitled"));
    };
    return <StorageLimitNoticeV1 locale={locale} onSaveStored={saveStored}><BrowserSaveStateV1 locale={locale} {...truth} failure={failure} onRetry={view.retryStore} viewer={following ?? view.viewer} cut={view.cut} handover={view.handover} onTakeOver={takeOver} onSaveFile={() => { const shown = active, id = host?.activeKey?.() ?? state.activeId, unstored = state.unstored; return save().catch((error) => { failed("saving the document as a file")(error); if (active === shown && state.unstored === unstored && (host?.activeKey?.() ?? state.activeId) === id) host?.notify?.(unstored ? documentLibraryTextV1(locale, "failedSave", { name: documentLibraryTextV1(locale, "untitled") }) : documentLibraryTextV1(locale, "failedSaveCurrent")); }); }} onOpenCopy={() => { const shown = active, id = state.activeId; return openCopy(locale).catch((error) => { failed("opening the document as a copy")(error); if (active === shown && state.activeId === id) host?.notify?.(documentLibraryTextV1(locale, "failedOpenCopy")); }); }} /></StorageLimitNoticeV1>;
  }

  /** 🪝️ The start view over the canvas of a shell that keeps its documents in the browser. */
  function ShellDocumentLibraryV1({ locale }: Readonly<{ locale: string }>): React.ReactElement | null {
    const view = React.useSyncExternalStore(documentLibraryViewV1.subscribe, documentLibraryViewV1.snapshot, documentLibraryViewV1.snapshot);
    if (host === null) return null;
    if (view.reopening) return <SharedBorderRow role="status" edges={["bottom"]} wrap scrollable={{ frameClassName: "max-h-[35%] shrink-0 bg-background" }} className="justify-center px-double py-single text-center text-sm">{documentLibraryTextV1(locale, "openingAgain")}</SharedBorderRow>;
    if (view.shown) return <ShownDocumentLibrary locale={locale} view={view} />;
    if (view.unstored) return <SharedBorderRow role="status" edges={["bottom"]} wrap scrollable={{ frameClassName: "max-h-[35%] shrink-0 bg-background" }} className="justify-center px-double py-single text-center text-sm">{localizedLabelTextV1({ en: browserStoreTextV1("en", "unavailable"), de: browserStoreTextV1("de", "unavailable") }, locale)}</SharedBorderRow>;
    return view.handover === "giving" || view.handover === "lost" ? <FrozenDocumentV1 locale={locale} handover={view.handover} /> : null;
  }

  /** ⏳️ Holds a site update until no open document has work that is not stored yet, and tells the shown save state. */
  function useHeldUpdateV1(blocked: boolean, failure?: Readonly<{ code: string; message?: string }>): void {
    const pending = React.useRef({ blocked, failure });
    pending.current = { blocked, failure };
    React.useEffect(() => { publish({ unsaved: blocked, failure }); }, [blocked, failure?.code, failure?.message]);
    React.useEffect(() => {
      let active = true;
      const stop = holdUpdateUntil(window, async () => {
        while (active && pending.current.blocked) {
          if (pending.current.failure) throw new Error(pending.current.failure.message ?? pending.current.failure.code);
          await new Promise((resolve) => setTimeout(resolve, 100));
        }
        if (!active) throw new Error("Update owner was removed before its work was saved");
      });
      return () => { active = false; stop(); };
    }, []);
  }

  return Object.freeze({
    ...activity,
    browserWriteGoneV1,
    browserBindingV1,
    browserDocumentTabV1,
    savedBrowserBlobHashesV1,
    withSavedBrowserBlobCustodyV1,
    browserDocumentWritersV1,
    releaseBrowserDocumentBindingV1,
    browserRecoveryBindingV1,
    browserRecoveryStoredV1,
    adoptRecoveredBrowserDocumentV1,
    useBrowserDocumentNameV1,
    storeShownV1,
    useBrowserDocumentOriginV1,
    documentStartingV1,
    documentLibraryViewV1,
    documentLibraryMenuEntriesV1,
    shellBrowserStartupV1,
    recoverBrowserDocumentV1,
    freshHistoryOfferV1,
    storedBackupV1,
    startFreshHistoryV1,
    keepInBrowserV1,
    openCreatedBrowserDocumentV1,
    keepImportedProgramV1,
    keepVerifiedImportedProgramV1,
    replaceBrowserDocumentV1,
    ShellDocumentSwitchCoverV1,
    ShellDocumentSaveStateV1,
    ShellDocumentLibraryV1,
    useHeldUpdateV1,
  });
}
