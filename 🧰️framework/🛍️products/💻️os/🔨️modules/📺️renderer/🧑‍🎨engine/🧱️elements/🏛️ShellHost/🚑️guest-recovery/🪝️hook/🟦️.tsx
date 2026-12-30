/** 🪝️ The shell's side of guest recovery: it hears lost instances, restarts them in place and shows what happened. */
import { documentSharingKeyV1 } from "../../../../../../🏪️store/👷️worker/🪪️sharing-key/🟦️.ts";
import { useEditorCoverV1 } from "../../../🚦️input-order/🪟️cover/🟦️.ts";
import { unthrottledPause } from "@semio-tech/framework/async/continuation";
import { useCallback, useEffect, useRef, useState, type ReactElement } from "../../../⚛️react-port/🟦️.ts";
import { Button, useShellScope } from "@semio-tech/ui-react";
import { onPluginInstancesLost, setPluginRecoveringV1, type PluginWasmHandle } from "../../../🔌️PluginRuntime/🟦️.tsx";
import { panelJsonFromState, parsePanelState } from "../../../🛠️ShellHelpers/📌️panel/🟦️.ts";
import { programHistoryProjectionsWithLoadV1 } from "../../../🛠️ShellHelpers/🔩️plumbing/🟦️.ts";
import { resolveFrameworkLayoutSeed } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import { releaseWindowPointersV1 } from "../../📨️window-invocation/🟦️.ts";
import { programHistoryKeyV1 } from "../../🪟️spawned-program/🟦️.ts";
import { withLocalizedWindowKindLabels } from "../../🧱️built-node-stores/🟦️.ts";
import { seededActiveWindowId } from "../../🎚️shell-model/🟦️.tsx";
import { downloadMediaExportBytes } from "../../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";
import { DOCUMENT_ARCHIVE_MEDIA_TYPE, documentArchiveFileNameV1 } from "../../../🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";
import { FOLDER_CHANGED_AT_HEADER, FOLDER_ENDPOINT_PATH } from "../../../../../../🏪️store/👷️worker/⚙️constants/🟦️.ts";
import { browserDocumentKeyV1, isBrowserFolderPathV1 } from "../../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🟦️.ts";
import { sharedBrowserFolderV1 } from "../../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🗄️indexed-db/🟦️.ts";
import { createInstanceUnderActorV1, hubActorOfInstanceV1, hubActorSpawnedEntryV1, rebindSpawnedInstanceV1 } from "../../🪪️hub-actor/🟦️.ts";
import { NoticeCell, NoticeStack } from "../../🧱️notice-bands/🟦️.tsx";
import { documentsOfInstanceV1, releasedDocumentsV1 } from "../../🗂️local-documents/🟦️.ts";
import type { OpenDocumentSession } from "../../🔒️identity-document-ports/🧰️identity-port-types/🟦️.ts";
import type { ShellCoreAfterApplyHostEffects } from "../../⚡️host-effects/🟦️.ts";
import type { useOpenDocument } from "../../🗄️shell-uri-documents/🔸️open-document/🟦️.ts";
import { decodeDocumentArchiveBytes, encodeDocumentArchiveBytes } from "../../../../../../../../../🔨️modules/🪢️wire-contracts/🟦️.ts";
import { rebindDocumentV1, type DocumentRebindPortV1 } from "../../🔗️document-rebind/🟦️.ts";
import { GUEST_WINDOWS_CHECK_MS_V1, GuestRecoveryV1, guestEditGuardV1, guestEditReplaysV1, guestRecoveryTextV1, guestSuccessorsV1, type GuestEditGuardV1, type GuestRecoveryDocumentV1, type GuestRecoveryPortV1, type GuestRecoveryStatusV1 } from "../🟦️.ts";

type BrowserBindingV1 = Extract<OpenDocumentSession["persistenceBindings"][number], { kind: "browser" }>;
type GuestDocumentV1 = GuestRecoveryDocumentV1 & Readonly<{ documentId: string; entry: OpenDocumentSession; edits: readonly Uint8Array[]; browserBinding: BrowserBindingV1 | undefined }>;

/** 🪟️ What the shell shows: why editing is paused or that a restart just ended, the program it names, and the ways out. */
export type GuestRecoveryViewV1 = Readonly<{ phase: GuestEditGuardV1 | "restarted"; unsaved: boolean; appId: string; retry: () => void; copy?: () => Promise<Uint8Array>; storedBackup?: (() => Promise<void>) | null }>;

/** 🚑️ Restarts the session's and the spawned programs' instances when their guest dies or their shard is lost. `holdAutosave` names the program whose own autosave waits, `null` ends the wait: between the start of an instance and the
 * return of its document the shell would take it for a new, unsaved program and attach the start document's folder to it. */
export function useGuestRecovery(core: ShellCoreAfterApplyHostEffects, openDocument: ReturnType<typeof useOpenDocument>["openDocument"], closeDocument: (runtimeKey: string, clientInstanceId?: string, workerClosed?: boolean, recoveringBinding?: BrowserBindingV1) => void, holdAutosave: (program: string | null) => void): GuestRecoveryViewV1 | null {
  const [statuses, setStatuses] = useState<ReadonlyMap<string, GuestRecoveryStatusV1>>(() => new Map());
  const appIds = useRef(new Map<string, string>());
  const held = useRef(new Set<string>());
  const scope = useShellScope();
  const windowsCheck = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  useEffect(() => () => clearTimeout(windowsCheck.current), []);
  const recovery = useRef<GuestRecoveryV1<GuestDocumentV1> | null>(null);
  recovery.current ??= new GuestRecoveryV1<GuestDocumentV1>((status) => {
    const pluginId = status.key.slice(0, status.key.indexOf("#"));
    setStatuses((current) => {
      const next = new Map(current).set(status.key, status);
      setPluginRecoveringV1(pluginId, [...next.values()].some((other) => other.key.startsWith(`${pluginId}#`) && other.phase !== "restarted"));
      return next;
    });
  });
  const ownRef = useRef({ openDocument, closeDocument, holdAutosave });
  ownRef.current = { openDocument, closeDocument, holdAutosave };
  const hold = useCallback((program: string, on: boolean) => {
    if (on) held.current.add(program);
    else held.current.delete(program);
    const session = core.sessionRef.current;
    const shown = session ? `${session.pluginId}:${session.instanceId}` : "";
    ownRef.current.holdAutosave(held.current.has(shown) ? shown : (held.current.values().next().value ?? null));
  }, []);

  const portOf = useCallback((handle: PluginWasmHandle, appId: string, lostInstanceId: number): GuestRecoveryPortV1<GuestDocumentV1> => {
    const { sessionRef, openDocumentSessionsRef, dispatch, spawnedWorkspacesRef, refreshUiRef } = core;
    const actor = hubActorOfInstanceV1(handle, lostInstanceId);
    const program = (instanceId: number) => ({ pluginId: handle.pluginId, appId, instanceId });
    const spawnedEntry = (instanceId: number) => {
      const host = sessionRef.current;
      return host ? hubActorSpawnedEntryV1(parsePanelState(host.viewState)?.spawnedApps ?? [], program(instanceId)) : undefined;
    };
    const rebindPort: Omit<DocumentRebindPortV1<GuestDocumentV1>, "open" | "release"> = {
      adopt: () => {},
      stored: async ({ entry, documentId, browserBinding }) => {
        if (entry.scope !== undefined) return true;
        if (browserBinding?.key !== undefined) return core.documents.browserRecoveryStoredV1(browserBinding.key);
        const folder = entry.persistenceBindings.find((binding) => binding.kind === "folder");
        if (!folder) return false;
        if (isBrowserFolderPathV1(folder.path)) return (await sharedBrowserFolderV1().read(browserDocumentKeyV1(folder.path, documentId))) !== undefined;
        const response = await fetch(`${FOLDER_ENDPOINT_PATH}?uri=${encodeURIComponent(`folder://${folder.path}`)}&documentId=${encodeURIComponent(documentId)}`, { method: "HEAD" });
        return response.ok && Number(response.headers.get(FOLDER_CHANGED_AT_HEADER)) > 0;
      },
      load: async ({ key }, instanceId, archive) =>
        core.loadDocumentArchive(handle, instanceId, decodeDocumentArchiveBytes(archive), () => true).catch((error: unknown) => {
          console.error(`[os-shell] ${key} could not be restored from the archive the shell holds`, error);
          return false;
        }),
      identity: async (instanceId) => (await handle.readAppDocumentIdentity?.(instanceId))?.parent_document_id ?? null,
      wait: unthrottledPause,
    };
    return {
      documents: (instanceId) =>
        documentsOfInstanceV1(openDocumentSessionsRef.current, releasedDocumentsV1, (entry) => entry.plugin === handle && entry.session.instanceId === instanceId)
          .map(([runtimeKey, entry]) => {
            const edits = entry.scope === undefined ? [...guestEditReplaysV1.edits(documentSharingKeyV1(entry.persistenceBindings ?? [], runtimeKey)), ...(entry.unwritten?.messages() ?? [])] : [];
            const previous = { handle, instanceId, receipt: { runtimeKey, clientInstanceId: entry.clientInstanceId } };
            const browserBinding = core.documents.browserRecoveryBindingV1(previous, entry.persistenceBindings);
            return { key: runtimeKey, documentId: entry.documentId, entry, edits, unsaved: (entry.pendingMutations ?? 0) > 0 && edits.length === 0, archive: entry.heldArchive, browserBinding };
          }),
      close: ({ key, entry, edits, browserBinding }) => {
        guestEditReplaysV1.keep(documentSharingKeyV1(entry.persistenceBindings ?? [], key), edits);
        ownRef.current.closeDocument(key, entry.clientInstanceId, false, browserBinding);
      },
      create: () => createInstanceUnderActorV1(handle, appId, actor),
      destroy: async (instanceId) => {
        try { await handle.destroyApp(instanceId); }
        finally { hold(`${handle.pluginId}:${instanceId}`, false); }
      },
      adopt: (previous, instanceId, reopens) => {
        guestSuccessorsV1.adopted(handle, previous, instanceId);
        const session = sessionRef.current;
        const sessionKey = (id: number) => `${handle.pluginId}:${appId}:${id}`;
        if (core.layoutSeedKeyRef.current === sessionKey(previous) || core.layoutCarryRef.current === sessionKey(previous)) core.layoutCarryRef.current = sessionKey(instanceId);
        if (reopens) hold(`${handle.pluginId}:${instanceId}`, true);
        if (session?.pluginId === handle.pluginId && session.instanceId === previous) {
          dispatch({ type: "SET_ERROR", value: null });
          const filled = reopens ? { documentInitialized: true } : {};
          sessionRef.current = { ...session, ...filled, instanceId };
          dispatch({ type: "SET_SESSION", value: (current) => (current?.instanceId === previous ? { ...current, ...filled, instanceId } : current) });
          return;
        }
        const spawned = spawnedEntry(previous);
        if (!spawned) return;
        spawnedWorkspacesRef.current.rekey({ id: spawned.id, ...program(previous) }, instanceId);
        dispatch({
          type: "SET_SESSION",
          value: (host) => {
            const panel = host ? parsePanelState(host.viewState) : null;
            return host && panel ? { ...host, viewState: { ...host.viewState, panelJson: panelJsonFromState({ ...panel, spawnedApps: [...rebindSpawnedInstanceV1(panel.spawnedApps, program(previous), instanceId)] }) } } : host;
          },
        });
      },
      reopen: async (document, instanceId) => {
        const { entry, browserBinding, key } = document;
        const open = async (replacement?: BrowserBindingV1) => {
          let receipt: Awaited<ReturnType<typeof openDocument>> = null;
          const release = () => {
            if (receipt === null) return;
            const opened = receipt;
            receipt = null;
            ownRef.current.closeDocument(opened.runtimeKey, opened.clientInstanceId);
          };
          const outcome = await rebindDocumentV1({
            ...rebindPort,
            open: async (_subject, _instanceId, holdsDocument) => {
              const session = sessionRef.current?.instanceId === instanceId ? sessionRef.current : { ...entry.session, instanceId };
              const bindings = replacement === undefined ? entry.persistenceBindings : entry.persistenceBindings.map(binding => binding === browserBinding ? replacement : binding);
              receipt = await ownRef.current.openDocument(entry.openingReference, bindings, { session, plugin: handle, programHoldsDocument: holdsDocument });
              return receipt !== null;
            },
            release,
          }, document, instanceId).catch(error => {
            release();
            throw error;
          });
          if (outcome === "rebound") return receipt;
          console.error(`[os-shell] ${key} could not be bound to the new instance: ${outcome}`);
          return null;
        };
        const previous = { handle, instanceId: entry.session.instanceId, receipt: { runtimeKey: key, clientInstanceId: entry.clientInstanceId } };
        const rebound = browserBinding === undefined
          ? await open() !== null
          : await core.documents.adoptRecoveredBrowserDocumentV1(previous, instanceId, browserBinding, open);
        if (!rebound) return false;
        if (sessionRef.current?.instanceId === instanceId) await refreshUiRef.current?.(sessionRef.current, { kind: "full" });
        return true;
      },
      ready: (instanceId) => hold(`${handle.pluginId}:${instanceId}`, false),
    };
  }, []);

  /** 🚪️ Nothing modal outlives the instance it asked: its dialog, and every menu and palette, whose rows were built for it. */
  const closeOverlaysOfLostInstance = useCallback((gone: Readonly<{ pluginId: string; instanceId: number }>, appId: string) => {
    const dialog = core.liveDialogRef.current;
    const controllerId = core.loadedPluginsRef.current.find((entry) => entry.handle.pluginId === gone.pluginId)?.manifest.apps.find((app) => app.id === appId)?.controllerId;
    if (dialog && (dialog.target === undefined ? dialog.origin.pluginId === gone.pluginId && dialog.origin.sessionInstanceId === gone.instanceId : dialog.target.controllerId === controllerId)) core.closeOwnedDialog(dialog.openingId);
    core.setShellContextMenu(null);
    core.dispatch({ type: "SET_SEARCH_OPEN", value: false });
    core.dispatch({ type: "SET_FIND_OPEN", value: false });
  }, []);

  useEffect(
    () =>
      onPluginInstancesLost((_shardIndex, lost) => {
        const session = core.sessionRef.current;
        if (!session) return;
        const programs = [session, ...(parsePanelState(session.viewState)?.spawnedApps ?? []).map((entry) => ({ pluginId: entry.pluginId, instanceId: entry.instanceId, app: { id: entry.appId } }))];
        for (const gone of lost) {
          const shown = programs.find((candidate) => candidate.pluginId === gone.pluginId && candidate.instanceId === gone.instanceId);
          const handle = core.loadedPluginsRef.current.find((entry) => entry.handle.pluginId === gone.pluginId)?.handle;
          if (!shown || !handle) continue;
          const slot = parsePanelState(session.viewState)?.spawnedApps.find((entry) => entry.pluginId === gone.pluginId && entry.instanceId === gone.instanceId)?.id ?? "session";
          const key = `${gone.pluginId}#${shown.app.id}#${slot}`;
          appIds.current.set(key, shown.app.id);
          guestSuccessorsV1.lost(handle, gone.instanceId);
          hold(`${gone.pluginId}:${gone.instanceId}`, false);
          releaseWindowPointersV1(scope.rootRef.current);
          closeOverlaysOfLostInstance(gone, shown.app.id);
          core.operationDocumentLoads.retire(gone.pluginId, gone.instanceId);
          core.documentLoadGateRef.current.retire(gone.pluginId, gone.instanceId);
          core.historyStore.update((projections) => programHistoryProjectionsWithLoadV1(projections, programHistoryKeyV1(gone), null));
          core.dispatch({ type: "SET_ERROR", value: null });
          void recovery.current?.lost(key, gone.instanceId, portOf(handle, shown.app.id, gone.instanceId));
        }
      }),
    [portOf, hold],
  );

  /** 🪟️ The safety net: a shell that shows no window after a restart gets the program's default layout back. */
  const restoreLostWindows = useCallback(() => {
    const session = core.sessionRef.current;
    if (!session || scope.rootRef.current?.querySelector("[data-window-focus-boundary]")) return;
    const locale = core.uiLocaleRef.current;
    const seed = resolveFrameworkLayoutSeed(session.app.defaultLayout, withLocalizedWindowKindLabels(session.app.windowKinds), core.shellStateRef.current.windowUi.appLabelsOverlay, core.uiTerminologyRef.current, locale);
    const restored = { ...session, documentInitialized: true };
    core.sessionRef.current = restored;
    core.extraWindowInstancesRef.current = seed.extraInstances;
    core.dispatch({ type: "SET_ERROR", value: null });
    core.dispatch({ type: "SET_SESSION", value: (current) => (current?.instanceId === session.instanceId ? { ...current, documentInitialized: true } : current) });
    core.dispatch({ type: "SET_EXTRA_WINDOW_INSTANCES", value: seed.extraInstances });
    core.dispatch({ type: "SET_SHELL_LAYOUT", value: seed.modeLayout });
    core.dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: seededActiveWindowId(seed.modeLayout) });
    core.showTransientNoticeRef.current(guestRecoveryTextV1(locale).layoutRestored, "warning");
    void core.refreshUiRef.current?.(restored, { kind: "full" })?.catch((error: unknown) => console.error("[os-shell] refreshing the restored layout failed", error));
  }, []);

  useEffect(() => {
    const done = [...statuses.values()].filter((status) => status.phase === "restarted");
    if (done.length === 0) return;
    const text = guestRecoveryTextV1(core.uiLocaleRef.current);
    const unsaved = done.some((status) => status.unsaved);
    core.showTransientNoticeRef.current(unsaved ? `${text.restarted} ${text.unsaved}` : text.restarted, unsaved ? "warning" : "info");
    setStatuses((current) => new Map([...current].filter(([, status]) => status.phase !== "restarted")));
    clearTimeout(windowsCheck.current);
    windowsCheck.current = setTimeout(restoreLostWindows, GUEST_WINDOWS_CHECK_MS_V1);
  }, [statuses]);

  const documents = [...core.openDocumentSessionsRef.current.values()];
  const guard = guestEditGuardV1([...statuses.values()].map((status) => status.phase), documents.map((entry) => entry.status?.writeFailure?.code));
  if (guard === null) return null;
  const status = [...statuses.values()].find((candidate) => candidate.phase === guard);
  const unwritable = documents.find((entry) => entry.status?.writeFailure !== undefined);
  const read = unwritable?.plugin.readAppDocumentArchive;
  const archive = status?.archive ?? unwritable?.heldArchive;
  const stoppedDocument = status?.phase === "stopped"
    ? recovery.current?.documents(status.key).find(document => document.archive === status.archive)
    : undefined;
  const storedBinding = stoppedDocument?.browserBinding ?? stoppedDocument?.entry.persistenceBindings.find(binding => binding.kind === "browser");
  return {
    phase: guard,
    unsaved: status?.unsaved ?? guard === "unwritable",
    appId: status ? (appIds.current.get(status.key) ?? status.key) : (unwritable?.session.app.id ?? ""),
    retry: () => void (status && recovery.current?.retry(status.key)),
    ...(storedBinding && stoppedDocument ? {
      storedBackup: core.documents.storedBackupV1(core.uiLocaleRef.current, storedBinding.key ?? stoppedDocument.documentId) ?? null,
    } : {}),
    ...(guard === "unwritable" && unwritable && read ? { copy: async () => encodeDocumentArchiveBytes(await read(unwritable.session.instanceId)) } : archive ? { copy: async () => archive } : {}),
  };
}

/** 📣️ The layer over the shell while editing is paused: it takes pointer and keys, says why, and offers the ways out. */
export function GuestRecoveryNotice({ recovery, locale }: Readonly<{ recovery: GuestRecoveryViewV1 | null; locale: string }>): ReactElement | null {
  const layer = useRef<HTMLDivElement | null>(null);
  const storedDownloadInFlight = useRef(false);
  const [preparingStored, setPreparingStored] = useState(false);
  const paused = recovery !== null && recovery.phase !== "restarted";
  useEditorCoverV1(layer, paused);
  if (recovery === null || recovery.phase === "restarted") return null;
  const text = guestRecoveryTextV1(locale);
  const { copy, storedBackup } = recovery;
  const downloadStored = async () => {
    if (!storedBackup || storedDownloadInFlight.current) return;
    storedDownloadInFlight.current = true;
    setPreparingStored(true);
    try {
      await storedBackup();
    } finally {
      storedDownloadInFlight.current = false;
      setPreparingStored(false);
    }
  };
  return (
    <div ref={layer} tabIndex={-1} data-editor-cover="" data-semio-edit-guard={recovery.phase} className="absolute inset-0 z-50 cursor-not-allowed bg-background/40">
      <NoticeStack orientation="horizontal" role="alert" data-semio-guest-recovery={recovery.phase} className="top-workbench left-1/2 max-w-[90vw] -translate-x-1/2 cursor-auto">
        <NoticeCell>
          <span>{text[recovery.phase]}</span>
          {recovery.unsaved && recovery.phase !== "unwritable" ? <span>{text.unsaved}</span> : null}
        </NoticeCell>
        {recovery.phase === "stopped" ? (
          <Button icon="rotate-ccw" type="button" variant="outline" id="s-guest-recovery-retry" onClick={recovery.retry}>
            {text.retry}
          </Button>
        ) : null}
        {storedBackup ? (
          <Button icon="download" type="button" variant="outline" id="s-guest-recovery-download-stored" onClick={() => void downloadStored()} disabled={preparingStored} aria-busy={preparingStored}>
            {preparingStored ? text.preparingStored : text.downloadStored}
          </Button>
        ) : null}
        {storedBackup === undefined && recovery.phase !== "restarting" && copy ? (
          <Button icon="download" type="button" variant="outline" id="s-guest-recovery-save-copy" onClick={() => void copy().then((bytes) => downloadMediaExportBytes(documentArchiveFileNameV1(recovery.appId, new Date()), DOCUMENT_ARCHIVE_MEDIA_TYPE, bytes))}>
            {text.saveCopy}
          </Button>
        ) : null}
        {recovery.phase === "stopped" ? (
          <Button icon="rotate-cw" type="button" variant="outline" id="s-guest-recovery-reload" onClick={() => window.location.reload()}>
            {text.reload}
          </Button>
        ) : null}
      </NoticeStack>
    </div>
  );
}
