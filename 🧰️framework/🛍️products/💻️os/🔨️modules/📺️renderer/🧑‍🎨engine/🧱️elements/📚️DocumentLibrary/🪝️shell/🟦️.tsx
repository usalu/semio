import { createDocumentPictureTrackerV1 } from "../🖼️thumbnail/🌐️browser/🟦️.ts";
import { documentActivityForRootV1 } from "../🧭️session/🪟️activity/🟦️.ts";
import { useEditorCoverV1 } from "../../🚦️input-order/🪟️cover/🟦️.ts";
import { SharedBorderRow, sharedBorderlessBoxProps } from "@semio-tech/ui-react";
import * as React from "../../⚛️react-port/🟦️.ts";
import type { ArtifactSyncStatus, PersistenceBinding } from "@semio-tech/framework/backbone";
import { deriveSavedStateV1 } from "../../🛠️ShellHelpers/💾️saved-state/🟦️.ts";
import { observeBrowserDocumentNameV1 } from "../📛️name/🟦️.ts";
import { createBrowserDocumentWritersV1 } from "../🗄️browser-documents/🟦️.ts";
import { parseSurfaceAppId, type AppDefinition } from "@semio-tech/framework";
import { decodeDocumentArchiveBytes, encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import type { PluginWasmHandle } from "../../🔌️PluginRuntime/🟦️.tsx";
import { saveBrowserFileV1 } from "../../../../../🏪️store/🌐️browser-store/📄️files/🟦️.ts";
import { BROWSER_STORE_POLICY_V1, browserStoreTextV1, createBrowserStoreV1, holdUpdateUntil, persistOnFirstSaveV1, type BrowserPersistenceV1, type BrowserStoreV1 } from "../../../../../🏪️store/🌐️browser-store/🟦️.ts";
import { openIndexedRecordStoreV1 } from "../../../../../🏪️store/🌐️browser-store/🗄️indexed-db/🟦️.ts";
import { browserBlobHolderV1, BROWSER_DOCUMENT_FILE_V1, browserLibraryV1, documentFileV1, storedDocumentFileV1, type BrowserBlobsV1, type BrowserLibraryV1 } from "../../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts";
import { browserBlobStore } from "../../../../../🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import { DocumentLibraryV1, documentLibraryFilesV1, documentLibraryTextV1, type DocumentLibraryCommandV1 } from "../🟦️.tsx";
import { createBrowserTabV1, type BrowserTabV1 } from "../../../../../🏪️store/🌐️browser-store/🤝️handover/🟦️.ts";
import { browserReferenceBookV1, chooseStartupDocumentV1, keepUnmergedV1, storeRecoveredV1, watchStartV1, drawingFailedToLoadV1, START_WATCH_V1, takeOpeningFaultV1, freshHistoryV1, settleForHandoverV1, BROWSER_LAST_DOCUMENT_KEY_V1, type BrowserDocumentRoleV1 } from "../🧭️session/🟦️.ts";
import { browserLibraryBlobsV1, createBrowserDocumentV1, createCreatedDocumentsV1, openBrowserDocumentV1, type BrowserDocumentProgramV1 } from "../🚪️opening/🟦️.ts";
import { BrowserSaveStateV1 } from "../💾️save-state/🟦️.tsx";
import { localizedLabelTextV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import { BusySignV1 } from "../../🏛️ShellHost/⏳️busy-sign/🟦️.tsx";
import { startingCoverV1 } from "../🚪️starting-cover/🟦️.ts";
import { beyondStorageV1, storageLimitV1 } from "../🧱️storage-limit/🟦️.ts";
import { StorageLimitNoticeV1 } from "../🧱️storage-limit/🟦️.tsx";
import { StuckProgramCoverV1 } from "../🪤️stuck-program/🟦️.tsx";
import { calmBeforeCameraV1, choiceAfterOpeningV1 } from "../../🏛️ShellHost/🔀️document-switch/🟦️.ts";
import { DocumentSwitchCoverV1 } from "../../🏛️ShellHost/🔀️document-switch/🟦️.tsx";
import { archiveDeclaresByteFilesV1, readArchiveByteReferencesV1 } from "../../🏛️ShellHost/📤️document-transfer-tabs/📦️archive-byte-references/🟦️.ts";
import { archiveByteFileStoreV1 } from "../../🏛️ShellHost/📤️document-transfer-tabs/🫧️byte-files/🟦️.ts";
import { keepBrowserImagesV1, type BrowserArchiveBlobSourceV1 } from "../../../../../🏪️store/🌐️browser-store/🫧️images/🟦️.ts";
import { storedReferenceLine } from "../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";

/** 🚩️ Whether this build keeps documents in the browser. */
export const shellBrowserDocumentsV1 = (flag: string | undefined, dataDirectory?: string): boolean => flag === "1" && (dataDirectory === undefined || dataDirectory === "/@browser" || dataDirectory.startsWith("/@browser/"));

const browserHistoryRows: ReadonlySet<string> = new Set(["framework.history.commitCheckpoint", "framework.history.checkin"]);

/** 📜️ Only the page owner starts a browser library and omits manual check-in rows. */
export function browserHistoryExclusionsV1(owner: boolean, flag: string | undefined, directory?: string) {
  return owner && shellBrowserDocumentsV1(flag, directory) ? browserHistoryRows : undefined;
}

export type ShellDocumentReceiptV1 = Readonly<{ runtimeKey: string; clientInstanceId: string }>;
export type ShellDocumentTaskV1 = Readonly<{ signal: AbortSignal; progress(completed: number, total: number | null): void }>;
/** 🔌️ What the library needs of the running shell. */
export type ShellDocumentHostV1 = Readonly<{
  programs(): readonly Readonly<{ handle: PluginWasmHandle; app: AppDefinition }>[];
  primaryApp(): AppDefinition | null;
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
  quiesce?(): Promise<void>;
  /** ⏳️ Whether the shown document is still being read back. */
  opening?(): boolean;
  /** 💬️ Says one sentence to the person. */
  notify?(sentence: string): void;
  close(receipt: ShellDocumentReceiptV1): void;
  destroy(handle: PluginWasmHandle, instanceId: number): Promise<void>;
  transfer(name: string, signal: AbortSignal, run: (task: ShellDocumentTaskV1) => Promise<void>): Promise<void>;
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
      load: async (archive, signal) => {
        await handle.loadAppDocumentArchive!(instanceId, decodeDocumentArchiveBytes(archive), signal, (status) => task.progress(status.completed, status.total));
        noteLoadedArchiveV1(`${handle.pluginId}:${instanceId}`, archive);
      },
      archive: async () => {
        const present = encodeDocumentArchiveBytes(await handle.readAppDocumentArchive!(instanceId, task.signal));
        noteLoadedArchiveV1(`${handle.pluginId}:${instanceId}`, present, false);
        return present;
      },
      identity: async () => (await handle.readAppDocumentIdentity(instanceId)).parent_document_id,
      attach: async (documentId, key) => {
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
  type ActiveDocument = Readonly<{ handle: PluginWasmHandle; app: AppDefinition; instanceId: number; role: BrowserDocumentRoleV1 }> & { receipt?: ShellDocumentReceiptV1 };
  let active: ActiveDocument | null = null;
  const shown = (id: string, document: ActiveDocument | null): void => {
    if (state.activeId !== null && state.activeId !== id) browserDocumentWritersV1.releaseIfUnused(tab, state.activeId);
    active = document;
    trackDocumentPictureV1(id, document);
    globalThis.localStorage?.setItem(BROWSER_LAST_DOCUMENT_KEY_V1, id);
    publish({ shown: false, activeId: id, command: undefined, rename: undefined, viewer: document?.role === "viewer", handover: undefined, ...(document?.role === "editor" ? { cut: false } : {}) });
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
    const store = await createBrowserStoreV1(await openIndexedRecordStoreV1(), typeof BroadcastChannel === "undefined" ? {} : { channel: new BroadcastChannel(BROWSER_STORE_POLICY_V1.name) });
    const blobs = browserLibraryBlobsV1(browserBlobStore({ factory: globalThis.indexedDB, storage: globalThis.navigator?.storage }));
    const library = browserLibraryV1(store, blobs);
    const storage = globalThis.navigator?.storage;
    persistOnFirstSaveV1(store, storage, (persistence) => publish({ persistence }));
    const references = browserReferenceBookV1(typeof BroadcastChannel === "undefined" ? undefined : new BroadcastChannel(BROWSER_STORE_POLICY_V1.name));
    tab = createBrowserTabV1({ store, locks: globalThis.navigator?.locks, channel: new BroadcastChannel(BROWSER_STORE_POLICY_V1.name), hooks: { handOver, handedOver: (id) => reopen(id, "viewer"), lost } });
    return { store, library, references, blobs, tab, persistence: (await storage?.persisted?.().catch(() => false)) ? ("persisted" as const) : undefined };
  })().catch((error: unknown) => { session = null; throw error; });

  /** 🎟️ Lends the library’s owning tab to browser-backed document attachments. */
  const browserDocumentTabV1 = async (): Promise<BrowserTabV1> => (await browserSession()).tab;
  const savedBrowserBlobHashesV1 = async (key: string): Promise<readonly string[]> => (await browserSession()).store.references(key);
  const browserDocumentWritersV1 = createBrowserDocumentWritersV1(browserDocumentTabV1);
  const releaseBrowserDocumentBindingV1 = browserDocumentWritersV1.release;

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

  type ViewState = Readonly<{ shown: boolean; activeId: string | null; openingId?: string; reopening?: boolean; stalled?: Readonly<{ id: string; name: string }>; unstored?: boolean; viewer?: boolean; cut?: boolean; handover?: "giving" | "lost" | "busy"; persistence?: BrowserPersistenceV1; unsaved?: boolean; failure?: Readonly<{ code: string; message?: string }>; command?: Readonly<{ kind: DocumentLibraryCommandV1; serial: number }>; rename?: Readonly<{ key: string; serial: number }> }>;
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
    let changed = false;
    void browserSession().then(({ store }) => {
      const stop = store.subscribe((change) => { if (change.id === id) changed = true; });
      void signs.answered.then(async () => {
        const opened = loadedBytesV1(program);
        if (opened !== undefined && currentSignsV1() === signs) await store.prove(id, opened);
      }).catch((error: unknown) => console.warn("[os-shell] the opened version could not be marked", error));
      void watchStartV1({
        bound,
        delivered: signs.delivered,
        answered: signs.answered,
        shown,
        confirmed: signs.confirmed,
        camera: () => cameraThereV1(signs),
        changed: () => changed || state.unsaved === true,
        superseded: () => currentSignsV1() !== signs || (state.activeId !== null && state.activeId !== id),
        stored: async () => (await store.read(id)) !== null,
        wait: (milliseconds) => new Promise((resolve) => setTimeout(resolve, milliseconds)),
        now: Date.now,
        reloadedAt: () => Number(globalThis.sessionStorage?.getItem(RELOADED_KEY + id) ?? 0) || null,
        reload: (at) => {
          globalThis.sessionStorage?.setItem(RELOADED_KEY + id, String(at));
          globalThis.localStorage?.setItem(BROWSER_LAST_DOCUMENT_KEY_V1, id);
          publish({ reopening: true });
          setTimeout(() => globalThis.location.reload(), 400);
        },
        stuck: () => {
          if (!documentSwitchesV1.choiceMark().running) documentSwitchesV1.current()?.end();
          publish({ shown: true, stalled: { id, name } });
        },
        log: (line) => console.warn(`[os-shell] ${line}`),
      }).then((outcome) => {
        if (outcome === "alive" || outcome === "stuck") openingStateV1.end();
      }).finally(stop);
    });
  }

  /** 🩺️ Watches a drawing opened after the start: it must come to rest and confirm its camera. */
  function watchLaterOpeningV1(id: string, name: string, document: ActiveDocument, signs: ReturnType<typeof currentSignsV1>): void {
    const rest = calmBeforeCameraV1(document.handle, document.instanceId, signs).then(() => {
      askCameraV1();
      if (!cameraThereV1(signs)) openingStateV1.end();
    });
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
        (receipt) => receipt === null ? publish({ shown: true }) : shown(opened.key, { ...opened, receipt }),
        (error: unknown) => { console.error("[os-shell] the startup document could not be bound", error); publish({ shown: true }); },
      ).finally(() => { starting = false; }), 0);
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

  async function openedVersionV1(id: string): Promise<Readonly<{ savedAt: number; bytes: Uint8Array }> | null> {
    const { store } = await browserSession(), kept = await store.proven(id);
    if (kept === null) return null;
    const newest = await store.read(id).catch(() => null);
    return newest !== null && !newest.recovered && newest.revision === kept.revision ? null : kept;
  }

  /** 🔖️ Whether a version of a drawing that opened once is kept beside the newest one. */
  const hasOpenedVersionV1 = (id: string): Promise<boolean> => openedVersionV1(id).then((kept) => kept !== null, () => false);

  /** 🧬️ Opens kept bytes of a drawing as a new one, with the images it names, and leaves that drawing as it is. */
  async function openAsNewV1(id: string, bytes: Uint8Array, name: string): Promise<void> {
    const { store, library, blobs } = await browserSession(), schema = (await library.list()).find((row) => row.id === id)?.schema ?? "";
    const references = await store.references(id).catch(() => []), key = await library.create(name, schema);
    if (references.length > 0) await blobs.hold(browserBlobHolderV1(key), references);
    const written = await store.write(key, bytes, null, { schema, references });
    if (!written.ok) throw new Error(`browser-document.not-stored: ${written.reason}`);
    globalThis.localStorage?.setItem(BROWSER_LAST_DOCUMENT_KEY_V1, key);
    globalThis.location.reload();
  }

  /** 🧊️ Says that a drawing's load stood still and offers the three ways on; none of them writes to that drawing. */
  function StalledDocumentV1({ locale, id, name, sentence = "stalled" }: Readonly<{ locale: string; id: string; name: string; sentence?: "stalled" | "takesLong" }>): React.ReactElement {
    const [said, setSaid] = React.useState<"noPrevious" | "unreadableStored" | "savedWithoutImages">();
    const act = (work: () => Promise<unknown>) => () => void work().catch((error: unknown) => {
      console.error("[os-shell] the stored drawing could not be taken", error);
      setSaid("unreadableStored");
    });
    const [opened, setOpened] = React.useState<number>();
    React.useEffect(() => { void openedVersionV1(id).then((kept) => setOpened(kept?.savedAt), () => setOpened(undefined)); }, [id]);
    const openPrevious = act(async () => {
      const bytes = await (await browserSession()).store.previous(id);
      if (bytes === null) return setSaid("noPrevious");
      await openAsNewV1(id, bytes, documentLibraryTextV1(locale, "previousName", { name }));
    });
    const openOpened = act(async () => {
      const kept = await openedVersionV1(id);
      if (kept === null) return setSaid("noPrevious");
      await openAsNewV1(id, kept.bytes, documentLibraryTextV1(locale, "previousName", { name }));
    });
    const saveStored = act(async () => {
      const { store, blobs } = await browserSession(), file = await storedDocumentFileV1(store, blobs, id, name);
      await saveBrowserFileV1({ document: globalThis.document }, file.name, file.bytes, { description: documentLibraryTextV1(locale, "fileKind"), mime: BROWSER_DOCUMENT_FILE_V1.mime, extension: BROWSER_DOCUMENT_FILE_V1.extension as `.${string}` });
      if (!file.complete) setSaid("savedWithoutImages");
    });
    const actionClass = "min-h-[24px] min-w-0 grow px-single py-single hover:bg-muted/40 pointer-coarse:min-h-[44px] [overflow-wrap:anywhere]";
    return <SharedBorderRow role="alert" wrap edges={["bottom"]} className="relative z-10 max-h-[45%] shrink-0 overflow-y-auto overscroll-contain bg-background text-sm">
      <p data-shared-border-cell="" className="min-w-0 grow px-double py-single [overflow-wrap:anywhere]">{documentLibraryTextV1(locale, said ?? sentence, { name })}</p>
      <button type="button" {...sharedBorderlessBoxProps} data-shared-border-cell="" className={actionClass} onClick={() => globalThis.location.reload()}>{documentLibraryTextV1(locale, "reload")}</button>
      {opened !== undefined && <button type="button" {...sharedBorderlessBoxProps} data-shared-border-cell="" className={actionClass} onClick={openOpened}>{documentLibraryTextV1(locale, "openOpened", { time: new Date(opened).toLocaleString(locale) })}</button>}
      <button type="button" {...sharedBorderlessBoxProps} data-shared-border-cell="" className={actionClass} onClick={openPrevious}>{documentLibraryTextV1(locale, "openPrevious")}</button>
      <button type="button" {...sharedBorderlessBoxProps} data-shared-border-cell="" className={actionClass} onClick={saveStored}>{documentLibraryTextV1(locale, "saveStored")}</button>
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
      {view.stalled !== undefined && <StalledDocumentV1 locale={locale} id={view.stalled.id} name={view.stalled.name || documentLibraryTextV1(locale, "untitled")} />}
      {ready === null
        ? <p role={unreadable ? "alert" : "status"} className="h-full w-full bg-background px-double py-double">{documentLibraryTextV1(locale, unreadable ? "failedList" : "loading")}</p>
        : <DocumentLibraryV1 library={ready.library} persistence={view.persistence ?? ready.persistence} locale={locale} activeId={host?.activeKey?.() ?? view.activeId} command={view.command} renameRequest={view.rename}
          onClose={view.activeId === null && host?.activeKey?.() == null ? undefined : () => publish({ shown: false, command: undefined, rename: undefined })}
          open={async (entry, signal) => {
            if (entry.id === (host?.activeKey?.() ?? view.activeId)) return publish({ shown: false, command: undefined, rename: undefined });
            await opening(entry.name || documentLibraryTextV1(locale, "untitled"), signal, async (port, cancel, roleOf) => { await roleOf(entry.id); await openBrowserDocumentV1(port, entry, cancel); return entry.id; });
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
  function openCreatedBrowserDocumentV1(documentId: string): Promise<boolean> {
    return createdDocuments.open(documentId, async (key) => {
      const { library } = await browserSession(), entry = (await library.list()).find((row) => row.id === key);
      if (entry === undefined) return false;
      await openInShell(entry.name, new AbortController().signal, async (port, signal, roleOf) => { await roleOf(key); await openBrowserDocumentV1(port, entry, signal); return key; });
      return true;
    });
  }

  /** 🚚️ One opening through the shell: the role is fixed before the program starts, and the started program is remembered as the open document. */
  async function openInShell(name: string, signal: AbortSignal, run: OpeningRun): Promise<void> {
    let claimed: string | null = null;
    let newClaimEpoch: number | undefined;
    const bound = host, { store } = await browserSession();
    if (bound === null) throw new Error("browser-document.shell-retired");
    if (!await choiceAfterOpeningV1(documentSwitchesV1, documentStartingV1)) throw new Error("browser-document.still-opening");
    const signs = renewSignsV1(openingFaultV1("later"), START_WATCH_V1.switchCalm);
    openingStateV1.begin();
    const release = openingStateV1.hold(), switching = documentSwitchesV1.begin(name);
    try {
      await bound.transfer(name, AbortSignal.any([signal, switching.signal]), async (task) => {
        let role: BrowserDocumentRoleV1 = "editor", document: ActiveDocument | null = null;
        const activeId = await run(
          { store, start: (schema) => startShellProgramV1(bound, schema, name, task, role, (started) => { document = started; }) },
          task.signal,
          async (id, forced) => {
            claimed = id;
            if (forced !== undefined) { role = forced; return; }
            const tab = (await browserSession()).tab, previous = tab.epoch(id), claim = await tab.claim(id);
            role = claim.role;
            newClaimEpoch = claim.role === "editor" && previous !== claim.epoch ? claim.epoch : undefined;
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
      if (claimed !== null && newClaimEpoch !== undefined) browserDocumentWritersV1.releaseIfUnused(tab, claimed, newClaimEpoch);
      if (claimed !== null && !signal.aborted && (drawingFailedToLoadV1(error) || await hasOpenedVersionV1(claimed))) publish({ shown: true, stalled: { id: claimed, name } });
      throw error;
    } finally {
      release();
      switching.end();
    }
  }

  const reopen = (id: string, role: BrowserDocumentRoleV1): void => {
    void browserSession().then(async ({ library }) => {
      const entry = (await library.list()).find((row) => row.id === id);
      if (entry) await openInShell(entry.name, new AbortController().signal, async (port, signal, roleOf) => { await roleOf(id, role); await openBrowserDocumentV1(port, entry, signal); return id; });
    }).catch((error: unknown) => console.error("[os-shell] the document could not be reopened", error));
  };

  const pause = (milliseconds: number) => new Promise((resolve) => setTimeout(resolve, milliseconds));

  /** 🤝️ Stops input and hands over once every given input ran and everything is stored. An input that never finishes does not hold the document: after the budget the other tab gets the last stored state and this one says so; with something unstored the document stays here. */
  async function handOver(id: string): Promise<boolean> {
    if (id !== state.activeId) return true;
    publish({ handover: "giving" });
    const settled = await settleForHandoverV1({ quiesce: async () => host?.quiesce?.(), unsaved: () => state.unsaved === true, pause, now: Date.now, budget: 8_000 });
    if (settled === "unsaved") publish({ handover: undefined });
    if (settled === "cut") publish({ cut: true });
    return settled !== "unsaved";
  }

  /** ⚡️ Another tab took the document by force: an unstored change stays on screen with a way to keep it. */
  function lost(id: string): void {
    if (id !== state.activeId) return;
    if (state.unsaved) publish({ handover: "lost" });
    else reopen(id, "viewer");
  }

  let pending: (ActiveDocument & Readonly<{ app: AppDefinition; documentId: string; key: string }>) | null = null;

  /** 🚪️ [`startingCoverV1`] of a start of this page: its ways out use the store alone. */
  function coverStartV1(locale: string, id: string, name: string, schema: string, cancel: () => void): ReturnType<typeof startingCoverV1> {
    const titled = name || documentLibraryTextV1(locale, "untitled");
    return startingCoverV1({
      host: globalThis.document,
      cancel,
      words: (word) => documentLibraryTextV1(locale, word, { name: titled }),
      named: name !== "",
      previous: async () => {
        const bytes = await (await browserSession()).store.previous(id);
        if (bytes === null) return "noPrevious";
        await openAsNewV1(id, bytes, documentLibraryTextV1(locale, "previousName", { name: titled }));
      },
      save: async () => {
        const { store, blobs } = await browserSession(), file = await storedDocumentFileV1(store, blobs, id, titled);
        await saveBrowserFileV1({ document: globalThis.document }, file.name, file.bytes, { description: documentLibraryTextV1(locale, "fileKind"), mime: BROWSER_DOCUMENT_FILE_V1.mime, extension: BROWSER_DOCUMENT_FILE_V1.extension as `.${string}` });
        return file.complete ? undefined : "savedWithoutImages";
      },
      fresh: async () => {
        const key = await (await browserSession()).library.create("", schema);
        globalThis.localStorage?.setItem(BROWSER_LAST_DOCUMENT_KEY_V1, key);
        globalThis.location.reload();
      },
    });
  }

  /** 🧭️ Decides the document before the first program starts: the last opened one, else a new one. The program is loaded with it before it is shown, so no unsaved drawing ever exists. `null` leaves the start to the shell, with the library over it. */
  async function shellBrowserStartupV1(enabled: boolean, handle: PluginWasmHandle, primary: AppDefinition, apps: readonly AppDefinition[], locale: string): Promise<Readonly<{ app: AppDefinition; instanceId: number }> | null> {
    const schema = primary.io?.artifactSchema;
    if (!enabled || !schema || !handle.loadAppDocumentArchive || !handle.readAppDocumentArchive) return null;
    starting = true;
    const controller = new AbortController(), { signal } = controller;
    let instanceId: number | null = null, opened: Readonly<{ id: string; name: string }> | null = null;
    let cover: ReturnType<typeof startingCoverV1> | undefined, newClaimEpoch: number | undefined;
    try {
      const { store, library, tab } = await browserSession();
      const chosen = chooseStartupDocumentV1(await store.list(), globalThis.localStorage?.getItem(BROWSER_LAST_DOCUMENT_KEY_V1) ?? null, schema);
      const key = chosen?.id ?? await library.create("", schema), previous = tab.epoch(key), claim = await tab.claim(key), { role } = claim;
      newClaimEpoch = claim.role === "editor" && previous !== claim.epoch ? claim.epoch : undefined;
      opened = { id: key, name: chosen?.name ?? "" };
      publish({ openingId: key });
      openingStateV1.begin();
      if (chosen !== null && chosen !== undefined) cover = coverStartV1(locale, chosen.id, chosen.name, schema, () => controller.abort());
      const app = role === "editor" ? primary : apps.find((row) => row.io?.artifactSchema === schema && parseSurfaceAppId(row.id).role === "viewer");
      if (app === undefined) throw new Error("browser-document.open-elsewhere");
      instanceId = await handle.createApp(app.id, browserActorV1());
      const stored = await store.read(key);
      if (stored !== null) {
        await handle.loadAppDocumentArchive(instanceId, decodeDocumentArchiveBytes(stored.bytes), signal, cover?.progress);
        signal.throwIfAborted();
        noteLoadedArchiveV1(`${handle.pluginId}:${instanceId}`, stored.bytes);
      } else {
        const born = encodeDocumentArchiveBytes(await handle.readAppDocumentArchive(instanceId, signal)), written = await store.write(key, born, null, { schema });
        if (!written.ok) throw new Error(`browser-document.not-stored: ${written.reason}`);
        noteLoadedArchiveV1(`${handle.pluginId}:${instanceId}`, born, false);
      }
      const documentId = (await handle.readAppDocumentIdentity(instanceId)).parent_document_id;
      signal.throwIfAborted();
      if (documentId === null) throw new Error("browser-document.identity-unavailable");
      pending = { handle, app, instanceId, documentId, key, role };
      const bound = new Promise<void>((resolve) => { boundStart = resolve; });
      const signs = renewSignsV1(openingFaultV1("start"));
      watchThisOpeningV1(key, `${handle.pluginId}:${instanceId}`, chosen?.name ?? "", bound, signs.presented, signs);
      return { app, instanceId };
    } catch (error) {
      starting = false;
      openingStateV1.end();
      if (!signal.aborted) console.error("[os-shell] no stored document could be started", error);
      if (instanceId !== null) void handle.destroyApp(instanceId).catch(() => {});
      if (opened !== null && newClaimEpoch !== undefined) browserDocumentWritersV1.releaseIfUnused(tab, opened.id, newClaimEpoch);
      if (await browserSession().then(() => false, () => true)) return startUnstoredV1(handle, primary);
      const rescue = opened !== null && (drawingFailedToLoadV1(error) || await hasOpenedVersionV1(opened.id));
      publish({ shown: true, ...(rescue && opened !== null ? { stalled: opened } : {}) });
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
          references: (key) => keepBrowserByteFilesV1(port, key, drawn),
          current: port.current,
          write: (key, references) => store.write(key, drawn, null, { schema: port.schema, references }),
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
    void (async () => {
      const { store, library } = await browserSession(), entry = (await library.list()).find((row) => row.id === id);
      if (entry === undefined) throw new Error("browser-document.entry-unavailable");
      const name = documentLibraryTextV1(locale, "freshName", { name: entry.name || documentLibraryTextV1(locale, "untitled") });
      await freshHistoryV1({
        fresh: async () => {
          const media = await document.handle.exportAppMedia!(document.instanceId, "fresh-history"), data = media === null ? "" : new TextDecoder().decode(media.data);
          if (!data.startsWith("pk:")) throw new Error("browser-document.fresh-history-unavailable");
          return Uint8Array.from(atob(data.slice(3)), (character) => character.charCodeAt(0));
        },
        references: () => store.references(id),
        keep: async (archive, references) => {
          const key = await library.create(name, entry.schema), written = await store.write(key, archive, null, { schema: entry.schema, references });
          if (written.ok) return key;
          await library.remove(key);
          throw new Error(`browser-document.not-stored: ${written.reason}`);
        },
        open: (key) => openInShell(name, signal, async (port, cancel, roleOf) => {
          const kept = (await library.list()).find((row) => row.id === key)!;
          await roleOf(key);
          await openBrowserDocumentV1(port, kept, cancel);
          return key;
        }),
      });
      host?.notify?.(documentLibraryTextV1(locale, "freshDone", { name }));
    })().catch((error: unknown) => {
      console.error("[os-shell] no fresh history could be started", error);
      host?.notify?.(documentLibraryTextV1(locale, "freshFailed"));
    });
  }

  /** 🫧️ Keeps the byte files `archive` declares with the stored drawing `key` and answers their references. */
  async function keepBrowserByteFilesV1(port: Readonly<{ handle: PluginWasmHandle; app: AppDefinition; instanceId: number; signal: AbortSignal; source?: BrowserArchiveBlobSourceV1 }>, key: string, archive: Uint8Array): Promise<readonly string[]> {
    const declared = archiveDeclaresByteFilesV1(port.app) ? await readArchiveByteReferencesV1(port.handle, port.instanceId, decodeDocumentArchiveBytes(archive), port.signal) : [];
    const line = storedReferenceLine(declared);
    return keepBrowserImagesV1(archiveByteFileStoreV1(), key, line === null ? [] : [line], port.signal, undefined, port.source);
  }

  /** 🆕️ A document a program's own command created, kept in this browser through the same binding the library opens with. */
  async function keepInBrowserV1<T>(port: Readonly<{ handle: PluginWasmHandle; app: AppDefinition; instanceId: number; name: string; schema: string; signal: AbortSignal; source?: BrowserArchiveBlobSourceV1; current(): boolean; identity(): Promise<string | null>; archive(): Promise<Uint8Array>; attach(documentId: string, binding: Extract<PersistenceBinding, { kind: "browser" }>): Promise<T | null>; close(receipt: T): Promise<void> }>): Promise<T> {
    const { store, library } = await browserSession(), key = await library.create(port.name, port.schema);
    let receipt: T | null = null, binding: Extract<PersistenceBinding, { kind: "browser" }> | undefined;
    const check = (): void => { port.signal.throwIfAborted(); if (!port.current()) throw new Error("browser-document.program-retired"); };
    try {
      check();
      const archive = await port.archive();
      check();
      const references = await keepBrowserByteFilesV1(port, key, archive);
      check();
      const written = await store.write(key, archive, null, { schema: port.schema, references });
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

  /** 📥️ Keeps a program an imported document file brought in as a stored document of its own and makes it the shown one. */
  async function keepImportedProgramV1(handle: PluginWasmHandle, app: AppDefinition, instanceId: number, name: string, signal: AbortSignal, source: BrowserArchiveBlobSourceV1): Promise<string | null> {
    const bound = host, schema = app.io?.artifactSchema;
    if (bound === null || !schema || !handle.readAppDocumentArchive) return null;
    let key = "";
    openingStateV1.begin();
    const receipt = await keepInBrowserV1({
      handle, app, instanceId, name, schema, signal, source, current: () => host?.currentProgram(handle, app, instanceId) === true,
      identity: async () => (await handle.readAppDocumentIdentity(instanceId)).parent_document_id,
      archive: async () => encodeDocumentArchiveBytes(await handle.readAppDocumentArchive!(instanceId, signal)),
      attach: (documentId, binding) => { key = binding.key!; return bound.attach(handle, app, instanceId, documentId, key, binding); },
      close: async receipt => bound.close(receipt),
    }).catch(error => { openingStateV1.end(); throw error; });
    const opened: ActiveDocument = { handle, app, instanceId, role: "editor", receipt };
    shown(key, opened);
    watchLaterOpeningV1(key, name, opened, renewSignsV1(openingFaultV1("later"), START_WATCH_V1.switchCalm));
    return key;
  }

  /** 💽️ Stores the open document as it is right now, over whatever its own writes have stored by then. */
  async function storePresentV1(store: BrowserStoreV1, id: string, present: Uint8Array): Promise<void> {
    const epoch = tab?.epoch(id);
    for (let attempt = 0; ; attempt++) {
      const written = await store.write(id, present, (await store.read(id))?.revision ?? null, epoch === undefined ? {} : { epoch });
      if (written.ok) return;
      if (written.reason !== "conflict" || attempt >= 4) throw new Error(`browser-document.not-stored: ${written.reason}`);
    }
  }

  let replacing: Promise<unknown> = Promise.resolve();

  /** 🔁️ Runs a load that replaces the content of the shown document, without losing that document: it is stored as it is,
   * released, and what the load brought in is kept as a document of its own. A refused load leaves the old one open. */
  function replaceBrowserDocumentV1<T>(name: string, load: () => Promise<T>, applied: (outcome: T) => boolean): Promise<T> {
    const next = replacing.catch(() => undefined).then(async () => {
      openingStateV1.begin();
      const release = openingStateV1.hold();
      try {
        const outcome = await replaceShownDocumentV1(name, load, applied);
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

  async function replaceShownDocumentV1<T>(name: string, load: () => Promise<T>, applied: (outcome: T) => boolean): Promise<T> {
    const bound = host, id = state.activeId, document = active, app = bound?.primaryApp() ?? null, schema = app?.io?.artifactSchema;
    const receipt = document?.receipt;
    if (bound === null || id === null || document === null || document.role !== "editor" || receipt === undefined || app === null || !schema || bound.instance?.() !== document.instanceId || !document.handle.readAppDocumentArchive) {
      try {
        return await load();
      } finally {
        openingStateV1.end();
      }
    }
    const { handle, instanceId } = document, signal = new AbortController().signal;
    const identity = async () => (await handle.readAppDocumentIdentity(instanceId)).parent_document_id;
    const archive = async () => encodeDocumentArchiveBytes(await handle.readAppDocumentArchive!(instanceId, signal));
    const [previous, present] = [await identity(), await archive()];
    if (previous === null) throw new Error("browser-document.identity-unavailable");
    const { store } = await browserSession();
    let loaded = false;
    const rebind = async (): Promise<void> => {
      document.receipt = await attachBrowserProgramV1(bound, handle, app, instanceId, previous, id, "editor", signal) ?? undefined;
      if (document.receipt === undefined) reopen(id, "editor");
    };
    bound.close(receipt);
    document.receipt = undefined;
    try {
      if (storageLimitV1.storable(handle, instanceId, present)) await storePresentV1(store, id, present);
      const outcome = await load();
      if (!applied(outcome)) {
        await rebind();
        return outcome;
      }
      loaded = true;
      let key = "";
      const receipt = await keepInBrowserV1({ handle, app, instanceId, name, schema, signal, current: () => host?.currentProgram(handle, app, instanceId) === true, identity, archive, attach: (documentId, binding) => { key = binding.key!; return bound.attach(handle, app, instanceId, documentId, key, binding); }, close: async value => bound.close(value) });
      const opened: ActiveDocument = { handle, app, instanceId, role: "editor", receipt };
      shown(key, opened);
      watchLaterOpeningV1(key, name, opened, renewSignsV1(openingFaultV1("later"), START_WATCH_V1.switchCalm));
      return outcome;
    } catch (error) {
      if (loaded) reopen(id, "editor");
      else await rebind();
      throw error;
    }
  }

  /** 🫥️ The switch cover over the canvas, unless another view of this binding already lies there. */
  function ShellDocumentSwitchCoverV1({ locale }: Readonly<{ locale: string }>): React.ReactElement {
    const view = React.useSyncExternalStore(documentLibraryViewV1.subscribe, documentLibraryViewV1.snapshot, documentLibraryViewV1.snapshot);
    return <><StuckProgramCoverV1 locale={locale} unsaved={view.unsaved === true} /><BusySignV1 locale={locale} /><DocumentSwitchCoverV1 switches={documentSwitchesV1} opening={openingStateV1} locale={locale} giveUp={() => documentLibraryViewV1.show()} covered={view.shown || view.handover === "giving" || view.handover === "lost"} late={(view.activeId ?? view.openingId) === undefined ? undefined : <StalledDocumentV1 locale={locale} id={(view.activeId ?? view.openingId)!} name={documentLibraryTextV1(locale, "untitled")} sentence="takesLong" />} /></>;
  }

  const takeOver = (): void => {
    const id = host?.activeKey?.() ?? state.activeId;
    if (id === null) return;
    void browserSession().then(async ({ tab }) => {
      if ((await tab.takeOver(id)).role === "editor") reopen(id, "editor");
      else publish({ handover: "busy" });
    }).catch((error: unknown) => console.error("[os-shell] the document could not be taken over", error));
  };

  /** 📄️ The open document as it is right now, stored or not, as the bytes of a file. */
  async function presentFile(locale: string): Promise<Readonly<{ name: string; bytes: Uint8Array }>> {
    if (state.unstored) {
      const name = documentLibraryTextV1(locale, "untitled"), archive = encodeDocumentArchiveBytes(await active!.handle.readAppDocumentArchive!(active!.instanceId, new AbortController().signal));
      return { name, bytes: await documentFileV1({ name, schema: "" }, archive, []) };
    }
    const { library, references } = await browserSession(), id = host?.activeKey?.() ?? state.activeId;
    if (id === null) throw new Error("browser-document.not-open");
    const entry = await library.list().then((rows) => rows.find((row) => row.id === id), () => undefined);
    const name = entry?.name || documentLibraryTextV1(locale, "untitled");
    const shown = state.activeId !== id
      ? await (host?.readArchive?.(id, new AbortController().signal) ?? Promise.reject(new Error("browser-document.archive-unavailable")))
      : active === null || active.role === "viewer" || !active.handle.readAppDocumentArchive ? undefined : encodeDocumentArchiveBytes(await active.handle.readAppDocumentArchive(active.instanceId, new AbortController().signal));
    const present = shown === undefined || beyondStorageV1(shown) ? undefined : { archive: shown, references: references(id), name, schema: entry?.schema ?? "" };
    return { name, bytes: await library.file(id, present) };
  }

  const openCopy = async (locale: string): Promise<void> => {
    const { library } = await browserSession(), copy = await library.open((await presentFile(locale)).bytes);
    const entry = (await library.list()).find((row) => row.id === copy)!;
    await openInShell(entry.name, new AbortController().signal, async (port, signal, roleOf) => { await roleOf(copy); await openBrowserDocumentV1(port, entry, signal); return copy; });
  };

  /** 💾️ The top-bar cell of a shell that keeps its documents in the browser: the save state once a document is open. */
  function ShellDocumentSaveStateV1({ locale, status, following }: Readonly<{ locale: string; status?: ArtifactSyncStatus | null; following?: boolean }>): React.ReactElement | null {
    const view = React.useSyncExternalStore(documentLibraryViewV1.subscribe, documentLibraryViewV1.snapshot, documentLibraryViewV1.snapshot);
    if (host === null || view.shown || (view.activeId === null && host.activeKey?.() == null && !view.unstored)) return null;
    const save = async (): Promise<void> => {
      const file = await presentFile(locale);
      await saveBrowserFileV1(window, file.name, file.bytes, { description: documentLibraryTextV1(locale, "title"), mime: BROWSER_DOCUMENT_FILE_V1.mime, extension: BROWSER_DOCUMENT_FILE_V1.extension as `.${string}` });
    };
    const failed = (doing: string) => (error: unknown) => console.error(`[os-shell] ${doing} failed`, error);
    const saved = status === undefined ? undefined : deriveSavedStateV1(status);
    const failure = view.unstored ? { code: "browser-unavailable" } : status?.writeFailure ?? view.failure;
    return <StorageLimitNoticeV1 locale={locale}><BrowserSaveStateV1 locale={locale} unsaved={saved === undefined || saved.kind === "unknown" ? view.unsaved : saved.kind === "unsaved"} failure={failure} viewer={following ?? view.viewer} cut={view.cut} handover={view.handover} onTakeOver={takeOver} onSaveFile={() => void save().catch(failed("saving the document as a file"))} onOpenCopy={() => void openCopy(locale).catch(failed("opening the document as a copy"))} /></StorageLimitNoticeV1>;
  }

  /** 🧊️ While a document is handed over, or after it was taken by force, nothing of it takes input. */
  function FrozenDocumentV1({ locale, handover }: Readonly<{ locale: string; handover: "giving" | "lost" }>): React.ReactElement {
    const cover = React.useRef<HTMLDivElement | null>(null);
    useEditorCoverV1(cover, true);
    return <div ref={cover} tabIndex={-1} data-editor-cover="" role="alert" className="absolute inset-0 z-40 flex items-center justify-center bg-background/80 px-double">{documentLibraryTextV1(locale, handover === "giving" ? "handingOver" : "lost")}</div>;
  }

  /** 🪝️ The start view over the canvas of a shell that keeps its documents in the browser. */
  function ShellDocumentLibraryV1({ locale }: Readonly<{ locale: string }>): React.ReactElement | null {
    const view = React.useSyncExternalStore(documentLibraryViewV1.subscribe, documentLibraryViewV1.snapshot, documentLibraryViewV1.snapshot);
    if (host === null) return null;
    if (view.reopening) return <SharedBorderRow role="status" edges={["bottom"]} className="max-h-[35%] shrink-0 justify-center overflow-y-auto bg-background px-double py-single text-center text-sm [overflow-wrap:anywhere]">{documentLibraryTextV1(locale, "openingAgain")}</SharedBorderRow>;
    if (view.shown) return <ShownDocumentLibrary locale={locale} view={view} />;
    if (view.unstored) return <SharedBorderRow role="status" edges={["bottom"]} className="max-h-[35%] shrink-0 justify-center overflow-y-auto bg-background px-double py-single text-center text-sm [overflow-wrap:anywhere]">{localizedLabelTextV1({ en: browserStoreTextV1("en", "unavailable"), de: browserStoreTextV1("de", "unavailable") }, locale)}</SharedBorderRow>;
    return view.handover === "giving" || view.handover === "lost" ? <FrozenDocumentV1 locale={locale} handover={view.handover} /> : null;
  }

  /** ⏳️ Holds a site update until no open document has work that is not stored yet, and tells the shown save state. */
  function useHeldUpdateV1(blocked: boolean, failure?: Readonly<{ code: string; message?: string }>): void {
    const pending = React.useRef(blocked);
    pending.current = blocked;
    React.useEffect(() => { publish({ unsaved: blocked, failure }); }, [blocked, failure?.code, failure?.message]);
    React.useEffect(() => holdUpdateUntil(window, async () => {
      while (pending.current) await new Promise((resolve) => setTimeout(resolve, 100));
    }), []);
  }

  return Object.freeze({
    ...activity,
    browserWriteGoneV1,
    browserBindingV1,
    browserDocumentTabV1,
    savedBrowserBlobHashesV1,
    browserDocumentWritersV1,
    releaseBrowserDocumentBindingV1,
    useBrowserDocumentNameV1,
    documentStartingV1,
    documentLibraryViewV1,
    documentLibraryMenuEntriesV1,
    shellBrowserStartupV1,
    recoverBrowserDocumentV1,
    freshHistoryOfferV1,
    startFreshHistoryV1,
    keepInBrowserV1,
    openCreatedBrowserDocumentV1,
    keepImportedProgramV1,
    replaceBrowserDocumentV1,
    ShellDocumentSwitchCoverV1,
    ShellDocumentSaveStateV1,
    ShellDocumentLibraryV1,
    useHeldUpdateV1,
  });
}
