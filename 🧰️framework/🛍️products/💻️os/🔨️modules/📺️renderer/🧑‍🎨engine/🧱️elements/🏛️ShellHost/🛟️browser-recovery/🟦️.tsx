/** 🛟️ The recovery of a shell without a server: a restart reloads the page, which opens the last saved document from the browser; a document that stops the program on every open is offered as a download, a new document or its last working copy. */
import * as React from "../../⚛️react-port/🟦️.ts";
import { Button, SharedBorderRow, sharedBorderlessBoxProps } from "@semio-tech/ui-react";
import { useLastPictureShownV1 } from "../../🌐️World3dHost/🖼️last-picture/🟦️.tsx";
import { browserDocumentKeyV1, type BrowserFolderV1 } from "../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🟦️.ts";
import { pluginActorTraps } from "../../🔌️PluginRuntime/🟦️.tsx";
import { localizedLabelTextV1 } from "../📣️replay-refusal/🟦️.ts";
import { downloadMediaExportBytes } from "../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";
import { DOCUMENT_ARCHIVE_MEDIA_TYPE, documentArchiveFileNameV1 } from "../../🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";
import { askRecoveryRestoreV1, BROWSER_RECOVERY_TEXT_V1, createDocumentOpeningV1, DOCUMENT_OPENING_TEXT_V1, documentOpeningV1, OPENING_STALL_MS, openingPhaseTextV1, forgetRecoveryStopsV1, noteRecoveryStopV1, RECOVERY_HEALTHY_MS, recoveryDocumentV1, recoveryStorageV1, recoveryRepeatsV1, recoveryStoppedTextV1, recoveryRestoreV1, rememberRecoveryDocumentV1, settleRecoveryRestoreV1, type RecoveryCopiesV1 } from "./🟦️.ts";

import { recoveryIntentAvailableV1 } from "../../📚️DocumentLibrary/🧭️session/🟦️.ts";
import type { LibraryRecoveryV1, LibraryStatesV1 } from "./📚️library/🟦️.ts";

const COPIES = "copies";
const LIBRARY_KEY = "library:";

/** 🗄️ The working copies in their own database, so that nothing done to the documents touches them. */
export function indexedDbRecoveryCopiesV1(factory: IDBFactory): RecoveryCopiesV1 {
  const store = async (mode: IDBTransactionMode, body: (store: IDBObjectStore) => IDBRequest): Promise<unknown> => {
    const database = await new Promise<IDBDatabase>((resolve, reject) => {
      const opening = factory.open("semio-recovery", 1);
      opening.onupgradeneeded = () => void opening.result.createObjectStore(COPIES);
      opening.onsuccess = () => resolve(opening.result);
      opening.onerror = () => reject(opening.error);
    });
    try {
      return await new Promise((resolve, reject) => {
        const transaction = database.transaction(COPIES, mode);
        const pending = body(transaction.objectStore(COPIES));
        transaction.oncomplete = () => resolve(pending.result);
        transaction.onabort = () => reject(transaction.error);
      });
    } finally {
      database.close();
    }
  };
  return {
    read: async (key) => (await store("readonly", (copies) => copies.get(key))) as Uint8Array | undefined,
    write: async (key, archive) => void (await store("readwrite", (copies) => copies.put(archive, key))),
  };
}

export type BrowserRecoveryProps = Readonly<{
  folder: BrowserFolderV1;
  path: string | null;
  appId: string | null;
  open: Readonly<{ documentId: string; saved: boolean }> | null;
  onForget: (documentId: string) => void;
  onRestore: (archive: File, accepted: () => void) => Promise<boolean>;
  notify?: (message: string) => void;
  noticeLocale?: () => string;
  copies?: RecoveryCopiesV1;
  /** 🧰️ Saves the drawing the shell's library keeps, with its byte files; without one the folder's archive is downloaded. */
  storedBackup?: () => Promise<void>;
  /** 📚️ Set where the browser library keeps the documents: it is then what is remembered, copied and left, not the folder. */
  library?: LibraryRecoveryV1;
}>;

type Recovery = Readonly<{ render: (locale: string) => React.ReactElement }>;

let registered: Recovery | null = null;

/** 🧷️ The recovery of this page's browser document, `null` in a shell that keeps its documents elsewhere. */
export const browserRecoveryV1 = (): Recovery | null => registered;

/** 🛟️ Keeps track of the open document while it works and provides what is shown when the program stops. */
export function BrowserRecoveryKeeperV1(props: BrowserRecoveryProps): null {
  const latest = React.useRef(props);
  latest.current = props;
  const inLibrary = props.library !== undefined;
  const copies = React.useMemo<RecoveryCopiesV1>(() => props.copies ?? (inLibrary
    ? { read: (key) => latest.current.library!.copy(key.slice(LIBRARY_KEY.length)), write: async () => undefined }
    : indexedDbRecoveryCopiesV1(globalThis.indexedDB)), [props.copies, inLibrary]);
  const { path, open } = props;
  const libraryKey = props.library?.open?.key ?? null, librarySaved = props.library?.open?.saved === true;
  const documentId = open?.documentId ?? null;
  const saved = open?.saved === true;

  React.useEffect(() => {
    registered = { render: (locale) => <BrowserRecoveryPanelV1 {...latest.current} copies={copies} locale={locale} /> };
    return () => void (registered = null);
  }, [copies]);
  React.useEffect(() => {
    const storage = recoveryStorageV1("localStorage");
    if (!storage) return;
    if (libraryKey !== null) rememberRecoveryDocumentV1(storage, { key: `${LIBRARY_KEY}${libraryKey}`, path: "library", documentId: libraryKey });
    else if (path !== null && documentId !== null) rememberRecoveryDocumentV1(storage, { key: browserDocumentKeyV1(path, documentId), path, documentId });
  }, [path, documentId, libraryKey]);

  React.useEffect(() => pluginActorTraps.subscribe(() => { const storage = recoveryStorageV1("sessionStorage"); if (storage) noteRecoveryStopV1(storage, { atMs: Date.now(), pageMs: performance.now(), opening: latest.current.open === null || documentOpeningV1.get() !== null }); }), []);

  const savedNow = React.useRef(saved);
  savedNow.current = saved;
  React.useEffect(() => {
    if (inLibrary || path === null || documentId === null) return;
    const key = browserDocumentKeyV1(path, documentId);
    let candidate: Uint8Array | null = null;
    let stopped = false;
    const unsubscribe = pluginActorTraps.subscribe(() => void (stopped = true));
    const timer = setInterval(() => {
      if (stopped) return;
      const survived = candidate;
      candidate = null;
      void (async () => {
        if (survived) await copies.write(key, survived);
        if (savedNow.current) candidate = (await latest.current.folder.read(key)) ?? null;
      })().catch((error: unknown) => console.warn("[os-shell] no working copy kept", error));
    }, RECOVERY_HEALTHY_MS);
    return () => {
      clearInterval(timer);
      unsubscribe();
    };
  }, [path, documentId, copies, inLibrary]);

  const restoring = React.useRef<string | null>(null);
  const mounted = React.useRef(false);
  const [restoreEpoch, setRestoreEpoch] = React.useState(0);
  React.useEffect(() => { mounted.current = true; return () => { mounted.current = false; }; }, []);
  React.useEffect(() => {
    const storage = recoveryStorageV1("sessionStorage");
    if (!storage) return;
    const wanted = recoveryRestoreV1(storage);
    const shown = libraryKey !== null ? (librarySaved ? `${LIBRARY_KEY}${libraryKey}` : null) : path !== null && documentId !== null && saved ? browserDocumentKeyV1(path, documentId) : null;
    if (wanted === null || shown === null || wanted === shown || restoring.current === wanted) return;
    let active = true;
    restoring.current = wanted;
    const accepted = () => { if (recoveryRestoreV1(storage) === wanted) settleRecoveryRestoreV1(storage); };
    void (async () => {
      try {
        const bytes = await copies.read(wanted);
        if (!active || recoveryRestoreV1(storage) !== wanted) return;
        if (!bytes) throw Error("working copy missing");
        const archive = new File([bytes as BlobPart], documentArchiveFileNameV1(latest.current.appId ?? "document", new Date()), { type: DOCUMENT_ARCHIVE_MEDIA_TYPE });
        if (!await latest.current.onRestore(archive, accepted)) throw Error("working copy was not accepted");
        accepted();
      } catch {
        if (active && recoveryRestoreV1(storage) === wanted) latest.current.notify?.(localizedLabelTextV1(BROWSER_RECOVERY_TEXT_V1.restoreFailed, latest.current.noticeLocale?.() ?? globalThis.navigator.language));
      } finally {
        if (restoring.current === wanted) {
          restoring.current = null;
          if (!active && mounted.current && recoveryRestoreV1(storage) === wanted) setRestoreEpoch((epoch) => epoch + 1);
        }
      }
    })();
    return () => { active = false; };
  }, [path, documentId, saved, copies, restoreEpoch, libraryKey, librarySaved]);

  return null;
}

export function BrowserRecoveryPanelV1({ folder, appId, onForget, copies, storedBackup, library, locale, reload = () => globalThis.location.reload() }: BrowserRecoveryProps & { readonly copies: RecoveryCopiesV1; readonly locale: string; readonly reload?: () => void }): React.ReactElement {
  const document = React.useMemo(() => recoveryDocumentV1(recoveryStorageV1("localStorage")), []);
  const [repeats, setRepeats] = React.useState(() => recoveryRepeatsV1(recoveryStorageV1("sessionStorage"), Date.now()));
  const [copy, setCopy] = React.useState(false);
  const text = (label: Readonly<Record<string, string>>) => localizedLabelTextV1(label, locale);
  const labels = BROWSER_RECOVERY_TEXT_V1;
  React.useEffect(() => pluginActorTraps.subscribe(() => queueMicrotask(() => setRepeats(recoveryRepeatsV1(recoveryStorageV1("sessionStorage"), Date.now())))), []);
  React.useEffect(() => {
    if (document) void copies.read(document.key).then((bytes) => setCopy(bytes !== undefined), () => setCopy(false));
  }, [document, copies]);

  const [states, setStates] = React.useState<LibraryStatesV1 | null>(null);
  const [backupNotice, setBackupNotice] = React.useState<"incomplete" | "failed" | null>(null);
  const backupTurn = React.useRef(0);
  const libraryDocument = library !== undefined && document !== null ? document.documentId : null;
  React.useEffect(() => {
    setBackupNotice(null);
    return () => { backupTurn.current++; };
  }, [libraryDocument, library]);
  React.useEffect(() => {
    if (libraryDocument !== null) void library!.states(libraryDocument).then(setStates, (error: unknown) => console.error("[os-shell] the stored states could not be read", error));
  }, [libraryDocument]);
  const stamped = (label: Readonly<Record<string, string>>, at: number) => text(label).replace("{time}", new Intl.DateTimeFormat(locale, { dateStyle: "medium", timeStyle: "medium" }).format(at));
  const restore = () => { void create(document!.key); };
  const download = () => {
    if (libraryDocument !== null) {
      const turn = ++backupTurn.current;
      setBackupNotice(null);
      return void library!.download(libraryDocument).then(complete => { if (turn === backupTurn.current && !complete) setBackupNotice("incomplete"); }, (error: unknown) => {
        console.error("[os-shell] the stored drawing could not be taken", error);
        if (turn === backupTurn.current) setBackupNotice("failed");
      });
    }
    void (storedBackup ?? backup)();
  };
  const backup = async () => {
    const bytes = document ? await (library ? library.copy(document.documentId) : folder.read(document.key)) : null;
    if (bytes) downloadMediaExportBytes(documentArchiveFileNameV1(appId ?? "document", new Date()), DOCUMENT_ARCHIVE_MEDIA_TYPE, bytes);
  };
  const create = async (wanted?: string) => {
    const session = () => recoveryStorageV1("sessionStorage");
    if (wanted !== undefined && !recoveryIntentAvailableV1(session)) return;
    if (library) {
      if (document) { try { await library.leave(document.documentId, wanted); } catch (error) { console.error("[os-shell] no new document to leave the stopped one for", error); return; } }
    } else {
      const listed = document ? await folder.list(document.path).catch(() => []) : [];
      if (wanted !== undefined) {
        const tab = session();
        if (!tab) return;
        try { askRecoveryRestoreV1(tab, wanted); if (recoveryRestoreV1(tab) !== wanted) return; } catch { return; }
      }
      for (const entry of listed) onForget(entry.documentId);
      if (document) onForget(document.documentId);
    }
    const storage = recoveryStorageV1("sessionStorage");
    if (storage) forgetRecoveryStopsV1(storage);
    reload();
  };

  return (
    <div className="flex h-full min-h-0 min-w-0 flex-col items-center justify-center-safe overflow-y-auto overscroll-contain p-double text-center [overflow-wrap:anywhere]" role="alert" data-semio-browser-recovery={repeats ? "repeats" : "once"}>
      <p className="text-sm font-medium">{text(labels.title)}</p>
      <p className="max-w-prose text-sm text-muted-foreground">{recoveryStoppedTextV1(recoveryStorageV1("sessionStorage"), Date.now(), repeats && copy && document !== null, locale)}</p>
      {backupNotice === null ? null : <p role="status" aria-live="polite">{text(backupNotice === "incomplete" ? labels.backupIncomplete : labels.backupFailed)}</p>}
      <SharedBorderRow wrap className="w-fit max-w-full shrink-0 [&_button]:max-w-full [&_button]:whitespace-normal">
        <Button icon="rotate-ccw" text={text(labels.restart)} onClick={reload} />
        {!library && repeats && copy && document ? <Button icon="undo-2" text={text(labels.restore)} onClick={restore} /> : null}
        <Button icon="download" text={states === null ? text(labels.backup) : stamped(states.earlier ? labels.backupEarlier : labels.backupLatest, states.savedAt)} onClick={download} />
        {states !== null && states.openedAt !== null && document ? <Button icon="undo-2" text={stamped(labels.restoreOpened, states.openedAt)} onClick={restore} /> : null}
        {repeats ? <Button icon="plus" text={text(labels.create)} onClick={() => void create()} /> : null}
      </SharedBorderRow>
    </div>
  );
}

/** 🚪️ Covers the editor while a saved document loads and, if it did not load whole, offers the original, another try or a new document. */
export function DocumentOpeningGateV1({ folder, path, appId, locale, onForget, children, storedBackup, opening = documentOpeningV1, reload = () => globalThis.location.reload() }: Readonly<{ folder: BrowserFolderV1; path: string | null; appId: string | null; locale: string; onForget: (documentId: string) => void; children: React.ReactNode; storedBackup?: (documentId: string) => (() => Promise<void>) | undefined; opening?: ReturnType<typeof createDocumentOpeningV1>; reload?: () => void }>): React.ReactElement {
  const state = React.useSyncExternalStore(opening.subscribe, opening.get, opening.get);
  const text = (label: Readonly<Record<string, string>>) => localizedLabelTextV1(label, locale);
  const pictured = useLastPictureShownV1();
  const held = state !== null && (state.kind !== "loading" || state.cancel !== undefined || !pictured);
  const gate = React.useRef<HTMLDivElement>(null);
  const editorFocus = React.useRef<HTMLElement | null>(null);
  React.useLayoutEffect(() => {
    const active = document.activeElement;
    if (active !== document.body && active !== editorFocus.current) return;
    if (held) gate.current?.focus({ preventScroll: true });
    else if (editorFocus.current?.isConnected) editorFocus.current.focus({ preventScroll: true });
  }, [held]);
  const [now, setNow] = React.useState(() => Date.now());
  React.useEffect(() => {
    if (state?.kind !== "loading") return;
    setNow(Date.now());
    const timer = setInterval(() => setNow(Date.now()), 1_000);
    return () => clearInterval(timer);
  }, [state?.kind]);
  const download = (original: Uint8Array) => {
    const stored = state === null ? undefined : storedBackup?.(state.documentId);
    if (stored) return void stored();
    downloadMediaExportBytes(documentArchiveFileNameV1(appId ?? "document", new Date()), DOCUMENT_ARCHIVE_MEDIA_TYPE, original);
  };
  const create = async () => {
    for (const listed of path === null ? [] : await folder.list(path).catch(() => [])) onForget(listed.documentId);
    if (state !== null) onForget(state.documentId);
    reload();
  };
  return (
    <div className="relative h-full min-h-0 w-full" data-semio-canvas-area="">
      <div className="contents" inert={held} onFocusCapture={(event) => { editorFocus.current = event.target; }}>{children}</div>
      {!held ? null : (
        <div ref={gate} tabIndex={-1} onKeyDown={(event) => event.stopPropagation()} className="absolute inset-0 z-50 flex min-w-0 flex-col items-center justify-center-safe overflow-y-auto overscroll-contain bg-background p-double text-center text-foreground [overflow-wrap:anywhere]" role={state.kind === "failed" ? "alert" : "status"} data-semio-document-opening={state.kind} data-semio-browser-recovery="">
          {state.kind === "loading" ? (
            <>
              <p className="text-sm font-medium">{state.cancelling ? text(DOCUMENT_OPENING_TEXT_V1.cancelling) : openingPhaseTextV1(state, locale)}</p>
              <progress className="max-w-full shrink-0" aria-label={openingPhaseTextV1(state, locale)} {...(Number.isFinite(state.total) && state.total > 0 && Number.isFinite(state.completed) ? { value: Math.max(0, Math.min(state.completed, state.total)), max: state.total } : {})} />
              {state.cancel === undefined ? null : <button type="button" {...sharedBorderlessBoxProps} className="min-h-[24px] max-w-full px-single py-single text-sm pointer-coarse:min-h-[44px] [overflow-wrap:anywhere]" data-semio-document-opening-cancel="" disabled={state.cancelling === true} onClick={opening.cancel}>{text(DOCUMENT_OPENING_TEXT_V1.cancel)}</button>}
              <p aria-live="off" className="text-sm text-muted-foreground">
                {[text(DOCUMENT_OPENING_TEXT_V1.seconds).replace("{seconds}", String(Math.max(0, Math.floor((now - state.startedAtMs) / 1_000)))), state.steps === null ? null : text(DOCUMENT_OPENING_TEXT_V1.steps).replace("{steps}", String(state.steps))].filter(Boolean).join(" · ")}
              </p>
              {now - state.movedAtMs < OPENING_STALL_MS ? null : (
                <>
                  <p className="text-sm">{text(DOCUMENT_OPENING_TEXT_V1.slow)}</p>
                  <SharedBorderRow wrap className="w-fit max-w-full shrink-0 [&_button]:max-w-full [&_button]:whitespace-normal">
                    <Button icon="rotate-ccw" text={text(DOCUMENT_OPENING_TEXT_V1.keep)} onClick={opening.keepWaiting} />
                    {state.original === null ? null : <Button icon="download" text={text(BROWSER_RECOVERY_TEXT_V1.backup)} onClick={() => download(state.original!)} />}
                  </SharedBorderRow>
                </>
              )}
            </>
          ) : (
            <>
              <p className="text-sm font-medium">{text(DOCUMENT_OPENING_TEXT_V1.title)}</p>
              <p className="max-w-prose text-sm text-muted-foreground">{text(DOCUMENT_OPENING_TEXT_V1.body)}</p>
              <SharedBorderRow wrap className="w-fit max-w-full shrink-0 [&_button]:max-w-full [&_button]:whitespace-normal">
                <Button icon="download" text={text(BROWSER_RECOVERY_TEXT_V1.backup)} onClick={() => download(state.original)} />
                <Button icon="rotate-ccw" text={text(DOCUMENT_OPENING_TEXT_V1.again)} onClick={reload} />
                <Button icon="plus" text={text(BROWSER_RECOVERY_TEXT_V1.create)} onClick={() => void create()} />
              </SharedBorderRow>
            </>
          )}
        </div>
      )}
    </div>
  );
}
