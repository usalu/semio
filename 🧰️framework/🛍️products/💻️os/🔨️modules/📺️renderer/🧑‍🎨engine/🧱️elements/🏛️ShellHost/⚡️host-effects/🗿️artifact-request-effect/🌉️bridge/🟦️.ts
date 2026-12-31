/** 🌉️ What the shell host lends to the artifact access port: its open programs, its local catalog's documents, their
 * document identity and content, the typed transaction route and their history changes. A kept document is opened and a
 * new one kept through the same local-first path the shell's own file commands use.
 *
 * 🧱️ Child module of {@link ../🟦️.ts | applyArtifactRequestEffect}. */
import { decodePackValue } from "@semio-tech/framework/packs";
import { readViteSEnv } from "../../../🔐️identity-binding/🟦️.ts";
import { shellBrowserDocumentsV1 } from "../../../../📚️DocumentLibrary/🪝️shell/🟦️.tsx";
import type { PersistenceBinding } from "@semio-tech/framework/backbone";
import { decodeDocumentArchiveBytes, encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { creatableArtifactKinds, parseSurfaceAppId } from "@semio-tech/framework";
import { awaitDemandInstallV1 } from "../../../🚀️plugin-lifecycle/⏳️on-demand-activation/🔀️install/🟦️.ts";
import { admitLocalDocument, retireLocalDocument } from "@semio-tech/framework/config/mutations";
import { keepArtifactOpeningV1 } from "../../../🗂️local-catalog/📥️artifact/💾️opening/🟦️.ts";
import { localCatalogBindingV1 } from "../../../🗂️local-catalog/🟦️.ts";
import { faultDisplayMessage } from "@semio-tech/framework/app-channel";
import { programHistoryKeyV1, spawnedProgramViewStateV1 } from "../../../🪟️spawned-program/🟦️.ts";
import { resolveManifestLabel } from "../../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { type ActiveSession } from "../../../../🐚️Shell/📦️program-sessions/🟦️.ts";
import type { ShellArtifactBridgeV1, ShellArtifactInstanceV1 } from "../../../🗿️artifact-access-port/🟦️.ts";
import type { ShellCoreAfterSpawnedSession } from "../../../🛫️spawned-session/🟦️.ts";
import { awaitSavedV1, deriveSavedStateV1, isUnsavedV1 } from "../../../../🛠️ShellHelpers/💾️saved-state/🟦️.ts";
import { documentActivityV1, watchDocumentActivityV1 } from "../../../🫀️document-activity/🟦️.ts";
import type { OpenDocumentSession } from "../../../🔒️identity-document-ports/🧰️identity-port-types/🟦️.ts";

const DOCUMENT_IDENTITY = "application/vnd.semio.document-identity";
/** ⏳️ How long a change waits for the hub before it is left to the worker's own retries. */
export const SHELL_ARTIFACT_ACKNOWLEDGE_MILLISECONDS_V1 = 5_000;
const faultCode = (bytes: Uint8Array): string => faultDisplayMessage(Array.from(bytes), decodePackValue).split(":")[0]!;

type Core = Pick<ShellCoreAfterSpawnedSession, "documents" | "loadedPluginsRef" | "sessionRef" | "spawnedAppsRef" | "openDocumentSessionsRef" | "historyStore" | "applyHistoryPatch" | "applyHostEffectsRef" | "captureProgramEffectOwner" | "localCatalogRef" | "localDataDir" | "readLocalDocumentRef" | "writeLocalDocumentRef" | "recordLocalCatalogRef" | "openDocumentRef" | "closeDocumentRef" | "documentAttachmentLane" | "catalog" | "installPlugin" | "pluginOpInFlightRef" | "refreshUiRef" | "uiTerminologyRef" | "uiLocaleRef" | "identityRef" | "sharedSpaceAccessRef">;

export function createShellArtifactBridgeV1({ documents, loadedPluginsRef, sessionRef, spawnedAppsRef, openDocumentSessionsRef, historyStore, applyHistoryPatch, applyHostEffectsRef, captureProgramEffectOwner, localCatalogRef, localDataDir, readLocalDocumentRef, writeLocalDocumentRef, recordLocalCatalogRef, openDocumentRef, closeDocumentRef, documentAttachmentLane, catalog, installPlugin, pluginOpInFlightRef, refreshUiRef, uiTerminologyRef, uiLocaleRef, identityRef, sharedSpaceAccessRef }: Core): ShellArtifactBridgeV1 {
  const own = new Map<string, Readonly<{ pluginId: string; instanceId: number; appId: string; name: string; receipt?: Readonly<{ runtimeKey: string; clientInstanceId: string }> }>>();
  const background = (pluginId: string, instanceId: number) => own.get(programHistoryKeyV1({ pluginId, instanceId }));
  const appOf = (pluginId: string, appId: string) => loadedPluginsRef.current.find((entry) => entry.handle.pluginId === pluginId)?.manifest.apps.find((candidate) => candidate.id === appId);
  const handleOf = (instance: ShellArtifactInstanceV1) => {
    const handle = loadedPluginsRef.current.find((entry) => entry.handle.pluginId === instance.pluginId)?.handle;
    if (handle === undefined) throw new Error(`program ${instance.pluginId} is not loaded`);
    return handle;
  };
  const sessionOf = (instance: ShellArtifactInstanceV1): ActiveSession | null => {
    const primary = sessionRef.current;
    if (primary == null) return null;
    if (primary.pluginId === instance.pluginId && primary.instanceId === instance.instanceId) return primary;
    const spawned = spawnedAppsRef.current.find((entry) => entry.pluginId === instance.pluginId && entry.instanceId === instance.instanceId) ?? background(instance.pluginId, instance.instanceId);
    const app = spawned && appOf(instance.pluginId, spawned.appId);
    return app ? { ...primary, pluginId: instance.pluginId, instanceId: instance.instanceId, app } : null;
  };
  const instanceOf = (pluginId: string, instanceId: number, appId: string, name: string): ShellArtifactInstanceV1 | null => {
    const app = appOf(pluginId, appId);
    if (app?.dialect === undefined) return null;
    const mounted = [...openDocumentSessionsRef.current.values()].find((entry) => entry.plugin.pluginId === pluginId && entry.session.instanceId === instanceId);
    return { pluginId, instanceId, kind: app.dialect.artifactKind, name, spaceId: mounted?.scope?.spaceId ?? "local", writable: app.role !== "viewer" };
  };
  const surfaceFor = (kind: string, role: "editor" | "viewer") => {
    for (const plugin of loadedPluginsRef.current) {
      const app = plugin.manifest.apps.find((candidate) => candidate.dialect?.artifactKind === kind && (candidate.role === "viewer") === (role === "viewer") && candidate.io?.artifactSchema);
      if (app !== undefined) return { pluginId: plugin.handle.pluginId, appId: app.id };
    }
  };
  const surfaceOf = (surface: Readonly<{ pluginId: string; appId: string }>): Readonly<{ kind: string; writable: boolean }> | null => {
    const app = appOf(surface.pluginId, surface.appId);
    if (app !== undefined) return app.dialect === undefined ? null : { kind: app.dialect.artifactKind, writable: app.role !== "viewer" };
    if (loadedPluginsRef.current.some((entry) => entry.handle.pluginId === surface.pluginId)) return null;
    try {
      const { dialect, role } = parseSurfaceAppId(surface.appId);
      return { kind: dialect.artifactKind, writable: role !== "viewer" };
    } catch {
      return null;
    }
  };
  const load = async (pluginId: string): Promise<void> => {
    const signal = new AbortController().signal;
    await awaitDemandInstallV1(() => installPlugin(pluginId), (waiting) => pluginOpInFlightRef.current.waitForRelease(pluginId, waiting), signal);
    const live = sessionRef.current;
    if (live !== null) void refreshUiRef.current?.(live, { kind: "full" }).catch(() => undefined);
  };
  const start = async (pluginId: string, appId: string, name: string): Promise<ShellArtifactInstanceV1> => {
    const instanceId = await handleOf({ pluginId } as ShellArtifactInstanceV1).createApp(appId);
    own.set(programHistoryKeyV1({ pluginId, instanceId }), { pluginId, instanceId, appId, name });
    return instanceOf(pluginId, instanceId, appId, name)!;
  };
  const editorOf = (kind: string) => surfaceFor(kind, "editor");
  const receiptOf = (instance: ShellArtifactInstanceV1) => own.get(programHistoryKeyV1(instance))?.receipt;
  const sessionEntry = (instance: ShellArtifactInstanceV1): OpenDocumentSession | undefined => {
    const receipt = receiptOf(instance);
    const entry = receipt && openDocumentSessionsRef.current.get(receipt.runtimeKey);
    return entry?.clientInstanceId === receipt?.clientInstanceId ? entry : undefined;
  };
  const reports = new Map<string, number>();
  const savedOf = (instance: ShellArtifactInstanceV1) => {
    const entry = sessionEntry(instance);
    if (entry === undefined) return { kind: "saved" } as const;
    const activity = documentActivityV1(entry);
    const before = reports.get(programHistoryKeyV1(instance));
    return before !== undefined && activity.reports <= before ? ({ kind: "unsaved", pending: 0, failure: null } as const) : deriveSavedStateV1(activity.status);
  };
  const discard = async (instance: ShellArtifactInstanceV1): Promise<void> => {
    own.delete(programHistoryKeyV1(instance));
    await documentAttachmentLane(handleOf(instance), instance.instanceId).drain().catch(() => {});
    await handleOf(instance).destroyApp(instance.instanceId).catch((error: unknown) => console.error("[os-shell] background artifact instance retirement failed", error));
  };
  const attach = async (instance: ShellArtifactInstanceV1, documentId: string, schema: string, binding: PersistenceBinding) => {
    const session = sessionOf(instance);
    if (session === null) return null;
    return openDocumentRef.current({ documentId, schema }, [binding], { plugin: handleOf(instance), background: true, programHoldsDocument: binding.kind === "browser", session: { pluginId: instance.pluginId, app: session.app, instanceId: instance.instanceId, viewState: spawnedProgramViewStateV1(session.viewState, session.app) } });
  };
  const offline = () => typeof navigator !== "undefined" && navigator.onLine === false;
  const archiveOf = async (instance: ShellArtifactInstanceV1) => {
    const read = handleOf(instance).readAppDocumentArchive;
    if (read === undefined) throw new Error("document-backbone.archive-reader-unavailable");
    return read(instance.instanceId);
  };
  return {
    closed() {
      const open = new Set([...openDocumentSessionsRef.current.values()].map((entry) => entry.documentId));
      return localCatalogRef.current.documents.flatMap((document) => {
        const surface = document.surface && surfaceOf(document.surface);
        return !surface || open.has(document.documentId) ? [] : [{ documentId: document.documentId, name: document.name, spaceId: "local", ...surface }];
      });
    },
    async open(documentId) {
      const document = localCatalogRef.current.documents.find((entry) => entry.documentId === documentId);
      const surface = document?.surface;
      if (document === undefined || surface === undefined) return "program";
      if (!loadedPluginsRef.current.some((entry) => entry.handle.pluginId === surface.pluginId)) await load(surface.pluginId);
      if (appOf(surface.pluginId, surface.appId)?.io?.artifactSchema !== document.schema) return "program";
      const bytes = await readLocalDocumentRef.current(document);
      if (bytes === null) return "archive";
      const instance = await start(surface.pluginId, surface.appId, document.name);
      let opened = false;
      try {
        const load = handleOf(instance).loadAppDocumentArchive;
        if (load === undefined) return "archive";
        await load(instance.instanceId, decodeDocumentArchiveBytes(bytes), new AbortController().signal, () => {});
        if ((await handleOf(instance).readAppDocumentIdentity(instance.instanceId)).parent_document_id !== documentId) return "archive";
        const receipt = await attach(instance, documentId, document.schema, localCatalogBindingV1(document));
        if (receipt === null) return "session";
        const key = programHistoryKeyV1(instance);
        own.set(key, { ...own.get(key)!, receipt });
        opened = true;
        return instance;
      } finally {
        if (!opened) await discard(instance);
      }
    },
    async openShared({ spaceId, artifactId, kind }, signal) {
      if (identityRef.current === null) return "signed-out";
      const role = sharedSpaceAccessRef.current.get(spaceId) === "viewer" ? "viewer" : "editor";
      const owner = creatableArtifactKinds(catalog).get(kind);
      if (surfaceFor(kind, role) === undefined && owner !== undefined) await load(owner);
      const surface = surfaceFor(kind, role);
      if (surface === undefined) return owner === undefined ? "kind" : "program";
      const instance = await start(surface.pluginId, surface.appId, artifactId);
      const key = programHistoryKeyV1(instance);
      const session = sessionOf(instance);
      const schema = session?.app.io?.artifactSchema;
      let receipt: Readonly<{ runtimeKey: string; clientInstanceId: string }> | null = null;
      try {
        if (session === null || schema === undefined) return "session";
        receipt = await openDocumentRef.current({ documentId: artifactId, schema, spaceId }, undefined, { plugin: handleOf(instance), background: true, predecessorClientInstanceId: null, current: () => !signal.aborted, session: { pluginId: instance.pluginId, app: session.app, instanceId: instance.instanceId, viewState: spawnedProgramViewStateV1(session.viewState, session.app) } }).catch((error: unknown) => {
          console.warn("[os-shell] a hub artifact session did not open", spaceId, artifactId, error);
          return null;
        });
        if (receipt === null || signal.aborted) return offline() ? "offline" : "session";
        own.set(key, { ...own.get(key)!, receipt });
        if ((await handleOf(instance).readAppDocumentIdentity(instance.instanceId)).parent_document_id !== artifactId) return "session";
        return { ...instance, spaceId };
      } finally {
        if (receipt === null || signal.aborted || sessionEntry(instance) === undefined) await discard(instance);
      }
    },
    mayShare: (spaceId) => sharedSpaceAccessRef.current.get(spaceId) !== "viewer",
    unsent: (instance) => isUnsavedV1(savedOf(instance)),
    pause: (milliseconds, signal) => new Promise<void>((resolve, reject) => {
      const timer = setTimeout(() => { signal.removeEventListener("abort", stop); resolve(); }, milliseconds);
      const stop = () => { clearTimeout(timer); reject(signal.reason); };
      if (signal.aborted) stop();
      else signal.addEventListener("abort", stop, { once: true });
    }),
    creatable() {
      const loaded = new Set(loadedPluginsRef.current.map((entry) => entry.handle.pluginId));
      const unloaded = [...creatableArtifactKinds(catalog)].flatMap(([kind, pluginId]) => (loaded.has(pluginId) ? [] : [kind]));
      const resident = loadedPluginsRef.current.flatMap((entry) => entry.manifest.apps.flatMap((app) => app.dialect?.artifactKind ?? [])).filter((kind) => editorOf(kind) !== undefined);
      return localDataDir || shellBrowserDocumentsV1(readViteSEnv("VITE_S_BROWSER_STORE"), localDataDir) ? [...new Set([...unloaded, ...resident])].sort() : [];
    },
    async spawn(kind, name) {
      if (!localDataDir && !shellBrowserDocumentsV1(readViteSEnv("VITE_S_BROWSER_STORE"), localDataDir)) return "no-data-folder";
      const owner = creatableArtifactKinds(catalog).get(kind);
      if (editorOf(kind) === undefined && owner !== undefined) await load(owner);
      const editor = editorOf(kind);
      if (editor !== undefined) return start(editor.pluginId, editor.appId, name);
      return owner === undefined ? "kind" : "program";
    },
    switching(name) {
      return shellBrowserDocumentsV1(readViteSEnv("VITE_S_BROWSER_STORE"), localDataDir) ? documents.documentSwitchesV1.begin(name).end : () => {};
    },
    async keep(instance, signal, progress) {
      const session = sessionOf(instance);
      const schema = session?.app.io?.artifactSchema;
      if (session === null || schema === undefined) throw new Error("natural-file.persistence-owner-unavailable");
      if (shellBrowserDocumentsV1(readViteSEnv("VITE_S_BROWSER_STORE"), localDataDir)) {
        await documents.keepInBrowserV1({
          handle: handleOf(instance), app: session.app, instanceId: instance.instanceId, name: instance.name, schema, signal, current: () => sessionOf(instance) !== null,
          identity: async () => (await handleOf(instance).readAppDocumentIdentity(instance.instanceId)).parent_document_id,
          archive: async () => encodeDocumentArchiveBytes(await handleOf(instance).readAppDocumentArchive!(instance.instanceId, signal)),
          attach: (documentId, binding) => attach(instance, documentId, schema, binding),
          close: async (receipt) => closeDocumentRef.current(receipt.runtimeKey, receipt.clientInstanceId),
        });
        return;
      }
      await keepArtifactOpeningV1({
        name: instance.name, schema, surface: { pluginId: instance.pluginId, appId: session.app.id }, dataDir: localDataDir, nowMs: Date.now(),
        signal, current: () => sessionOf(instance) !== null, progress,
        identity: () => handleOf(instance).readAppDocumentIdentity(instance.instanceId),
        archive: () => archiveOf(instance),
        write: (admission) => writeLocalDocumentRef.current(admission),
        attach: (admission) => attach(instance, admission.document.documentId, schema, localCatalogBindingV1(admission.document)),
        record: async (document) => (await recordLocalCatalogRef.current(admitLocalDocument(document))) !== null,
        publish: () => true,
        close: async (receipt) => closeDocumentRef.current(receipt.runtimeKey, receipt.clientInstanceId),
        unlist: async (document) => { await recordLocalCatalogRef.current(retireLocalDocument(document.documentId)); },
        report: (error) => console.error("[os-shell] created artifact retirement failed", error),
      });
    },
    discard,
    describe: async (instance) => await handleOf(instance).readDecodedState(instance.instanceId, { part: "schema", kind: instance.kind }) as Readonly<Record<string, unknown>>,
    title: (kind) => {
      const spec = loadedPluginsRef.current.flatMap((entry) => entry.manifest.artifactKinds ?? []).find((entry) => entry.id === kind);
      return spec ? resolveManifestLabel(spec.label, uiTerminologyRef.current, uiLocaleRef.current) || kind : kind;
    },
    async claim(instance, documentId) {
      const claimed = await handleOf(instance).transactionPrepare(instance.instanceId, documentId, { form: "owner", mutationId: DOCUMENT_IDENTITY, payload: new TextEncoder().encode(documentId) });
      return claimed.rejection === null ? null : faultCode(claimed.rejection);
    },
    async release(instance) {
      const key = programHistoryKeyV1(instance);
      reports.delete(key);
      const entry = own.get(key);
      if (entry === undefined) return;
      const mine = (other: Readonly<{ pluginId: string; instanceId: number }> | null | undefined) => other?.pluginId === instance.pluginId && other.instanceId === instance.instanceId;
      if (mine(sessionRef.current) || spawnedAppsRef.current.some(mine)) {
        own.delete(key);
        return;
      }
      if (entry.receipt !== undefined) await closeDocumentRef.current(entry.receipt.runtimeKey, entry.receipt.clientInstanceId);
      await discard(instance);
    },
    instances() {
      const primary = sessionRef.current;
      if (primary == null) return [];
      const open = [{ pluginId: primary.pluginId, instanceId: primary.instanceId, appId: primary.app.id, label: primary.app.id }, ...spawnedAppsRef.current, ...[...own.values()].map((entry) => ({ ...entry, label: entry.name }))];
      return open.flatMap(({ pluginId, instanceId, appId, label }) => {
        const instance = instanceOf(pluginId, instanceId, appId, label);
        const receipt = instance === null ? undefined : receiptOf(instance);
        return instance === null || (receipt !== undefined && sessionEntry(instance) === undefined) ? [] : [instance];
      });
    },
    async identity(instance) {
      const identity = await handleOf(instance).readAppDocumentIdentity(instance.instanceId);
      return identity.parent_document_id === null ? null : { documentId: identity.parent_document_id, revision: String(identity.base_revision) };
    },
    content: (instance, checkpoint) => handleOf(instance).readDecodedState(instance.instanceId, checkpoint === undefined ? { part: "document" } : { part: "document", at: { checkpointId: checkpoint } }),
    children: async (instance) => await handleOf(instance).readDecodedState(instance.instanceId, { part: "children" }) as Awaited<ReturnType<ShellArtifactBridgeV1["children"]>>,
    async apply(instance, transactionId, mutation) {
      const handle = handleOf(instance);
      const held = sessionEntry(instance);
      if (held?.scope !== undefined) reports.set(programHistoryKeyV1(instance), documentActivityV1(held).reports);
      const prepared = await handle.transactionPrepare(instance.instanceId, transactionId, { form: "owner", mutationId: "application/json", payload: new TextEncoder().encode(JSON.stringify(mutation)) });
      if (prepared.rejection !== null) return faultCode(prepared.rejection);
      const committed = await handle.transactionCommit(instance.instanceId, transactionId);
      if (!("rejection" in committed)) return null;
      await handle.transactionRollback(instance.instanceId, transactionId).catch(() => {});
      return faultCode(committed.rejection);
    },
    async publish(instance, signal) {
      const session = sessionOf(instance);
      if (session === null) return;
      if (sessionEntry(instance)?.scope !== undefined) {
        const key = programHistoryKeyV1(instance);
        if (savedOf(instance).kind !== "saved") await awaitSavedV1({ saved: () => savedOf(instance), signal, timeoutMs: SHELL_ARTIFACT_ACKNOWLEDGE_MILLISECONDS_V1 });
        if (savedOf(instance).kind === "saved") reports.delete(key);
      } else if (background(instance.pluginId, instance.instanceId) !== undefined) {
        const documentId = (await handleOf(instance).readAppDocumentIdentity(instance.instanceId)).parent_document_id;
        const document = localCatalogRef.current.documents.find((entry) => entry.documentId === documentId);
        if (document !== undefined && !(await writeLocalDocumentRef.current({ document, archive: encodeDocumentArchiveBytes(await archiveOf(instance)), binding: localCatalogBindingV1(document) }))) throw new Error("natural-file.archive-not-persisted");
      }
      applyHistoryPatch(await handleOf(instance).readHistory(instance.instanceId), false, { pluginId: instance.pluginId, instanceId: instance.instanceId });
      await applyHostEffectsRef.current([], session, { kind: "full" }, captureProgramEffectOwner(session));
    },
    subscribe(instance, changed) {
      const key = programHistoryKeyV1(instance);
      let last: unknown = historyStore.get()[key];
      const history = historyStore.subscribe(() => {
        const next: unknown = historyStore.get()[key];
        if (next === last) return;
        last = next;
        changed();
      });
      const entry = sessionEntry(instance);
      const activity = entry === undefined ? undefined : watchDocumentActivityV1(entry, changed);
      return () => {
        history();
        activity?.();
      };
    },
  };
}
