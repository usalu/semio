import { decodeBackboneWorkerResponse, encodeBackboneWorkerRequest, type BackboneWorkerResponse } from "@semio-tech/framework/backbone";
import { localCatalogActorConfig } from "@semio-tech/framework/backbone/config-lane";
import { admitLocalDocument, LOCAL_CATALOG_CONFIG_SCHEMA, retireLocalDocument, type LocalCatalog, type LocalCatalogConfigMutation, type LocalDocument } from "@semio-tech/framework/config/mutations";
import { LOCAL_CATALOG_WRITE_DEADLINE_MS_V1, decodeLocalCatalogArchiveV1, foldLocalCatalogEnvelopesV1, localCatalogMutationEnvelopeV1 } from "../../../🧱️elements/🏛️ShellHost/🗂️local-catalog/🟦️.ts";
import { awaitLocalCatalogMutationV1 } from "../../../🧱️elements/🏛️ShellHost/🗂️local-catalog/💾️acknowledgment/🟦️.ts";

import { boundedLocalArtifactTextV1, localArtifactFolderPathV1 } from "../../../🧱️elements/🏛️ShellHost/🗂️local-catalog/📥️artifact/🟦️.ts";
import { canKeepGeneratedFolderArtifactV1, notifyGeneratedFolderPublicationPendingV1, recordGeneratedFolderCatalogV1, recoverGeneratedFolderArtifactsV1 } from "../../../🧱️elements/🏛️ShellHost/🗂️local-catalog/📥️artifact/generated-folder.ts";

import { sharedBrowserFolderV1 } from "../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🗄️indexed-db/🟦️.ts";

const GRANT = { maximumItems: 1024, maximumCopyBytes: 65536, maximumCapacityBytes: 65536, maximumReleaseBytes: 65536, maximumDepth: 64 } as const;

/** 🗂️ The page's client of the device's local document catalog: the SAME event-sourced `os.config.local-catalog` facet React's shell opens on the backbone store worker (folder lane under `<dataDir>/os`), so a document kept from either renderer is listed by both. Mutations carry React's own envelope and wait for React's verified read-back. */
export type WgpuLocalCatalog = Readonly<{
  admit: (document: LocalDocument) => Promise<boolean>;
  retire: (documentId: string) => Promise<boolean>;
  catalog: () => LocalCatalog;
  generatedFolder: () => string | null;
  publishGenerated: (documentId: string, generation: string) => Promise<boolean>;
  dispose: () => void;
}>;

export type WgpuLocalCatalogOptions = Readonly<{
  dataDir: string | undefined;
  actor: string;
  workerFactory?: () => Worker;
  onChange: (catalog: LocalCatalog) => void;
}>;

/** 🗂️ Opens the facet on its own store worker; the catalog follows the store's archive and other tabs' mutations. */
export function createWgpuLocalCatalog(options: WgpuLocalCatalogOptions): WgpuLocalCatalog {
  const worker = options.workerFactory?.() ?? new Worker(new URL("../../../../../🏪️store/👷️worker/🟦️.ts", import.meta.url), { type: "module" });
  const clientInstanceId = crypto.randomUUID();
  const abort = new AbortController();
  let current: LocalCatalog = { documents: [] };
  let ready = false;
  let owner: { readonly status: (persisted: boolean) => void; readonly archive: (bytes: Uint8Array) => void } | undefined;
  let queue: Promise<unknown> = Promise.resolve();
  const publish = (next: LocalCatalog): void => {
    current = next;
    options.onChange(next);
  };
  worker.onmessage = (event: MessageEvent<BackboneWorkerResponse | { readonly wire: Uint8Array }>) => {
    const message = "wire" in event.data ? decodeBackboneWorkerResponse(event.data.wire) : event.data;
    if (abort.signal.aborted || message.kind !== "event" || message.documentId !== LOCAL_CATALOG_CONFIG_SCHEMA || message.clientInstanceId !== clientInstanceId) return;
    const change = message.event;
    if (change.kind === "documentArchiveReplaced") {
      const decoded = decodeLocalCatalogArchiveV1(change.archive);
      if (decoded === undefined) return;
      ready = true;
      publish(decoded);
      notifyGeneratedFolderPublicationPendingV1();
      owner?.archive(change.archive);
    } else if (change.kind === "documentArchiveAbsent") {
      ready = true;
      publish({ documents: [] });
      notifyGeneratedFolderPublicationPendingV1();
    } else if (change.kind === "remoteMutations") publish(foldLocalCatalogEnvelopesV1(current, change.envelopes));
    else if (change.kind === "status") owner?.status(change.persisted && change.pendingMutations === 0 && change.writeFailure === undefined);
  };
  worker.postMessage({ wire: encodeBackboneWorkerRequest({ kind: "open", clientInstanceId, ...localCatalogActorConfig(options.actor, GRANT, options.dataDir) }) });
  const record = (mutation: LocalCatalogConfigMutation, optimistic = true): Promise<LocalCatalog | null> => {
    const commit = queue.catch(() => null).then(async () => {
      if (abort.signal.aborted) return null;
      const envelope = localCatalogMutationEnvelopeV1(options.actor, mutation, current);
      const next = optimistic ? foldLocalCatalogEnvelopesV1(current, [envelope]) : null;
      const acknowledged = await awaitLocalCatalogMutationV1({
        mutation, signal: abort.signal, timeoutMs: LOCAL_CATALOG_WRITE_DEADLINE_MS_V1, current: () => !abort.signal.aborted,
        subscribe: (listener) => {
          if (owner !== undefined) throw new Error("local-catalog.commit-owner-busy");
          owner = { status: listener.status, archive: (bytes) => { const catalog = decodeLocalCatalogArchiveV1(bytes); if (catalog !== undefined) listener.archive(catalog); } };
          return () => { owner = undefined; };
        },
        submit: () => {
          worker.postMessage({ wire: encodeBackboneWorkerRequest({ kind: "send", documentId: LOCAL_CATALOG_CONFIG_SCHEMA, clientInstanceId, message: { kind: "localMutations", envelopes: [envelope] } }) });
          if (next !== null) publish(next);
        },
        probe: () => worker.postMessage({ wire: encodeBackboneWorkerRequest({ kind: "send", documentId: LOCAL_CATALOG_CONFIG_SCHEMA, clientInstanceId, message: { kind: "externalChanged" } }) }),
      });
      return acknowledged;
    });
    queue = commit;
    return commit;
  };
  const generatedFolder = () => !abort.signal.aborted && canKeepGeneratedFolderArtifactV1(options.dataDir) ? options.dataDir : null;
  const catalogPort = {
    ready: () => ready && !abort.signal.aborted,
    catalog: () => current,
    record: (mutation: LocalCatalogConfigMutation) => ready && !abort.signal.aborted ? record(mutation, false) : Promise.resolve(null),
  };
  const recoverable = generatedFolder();
  if (recoverable !== null) recoverGeneratedFolderArtifactsV1(recoverable, abort.signal, catalogPort);
  return {
    admit: async (document) => (await record(admitLocalDocument(document))) !== null,
    retire: async (documentId) => (await record(retireLocalDocument(documentId))) !== null,
    catalog: () => current,
    generatedFolder,
    publishGenerated: async (documentId, generation) => {
      const dataDir = generatedFolder();
      if (dataDir === null || !boundedLocalArtifactTextV1(documentId) || !boundedLocalArtifactTextV1(generation)) return false;
      const path = await localArtifactFolderPathV1(dataDir, documentId);
      if (path === null || abort.signal.aborted) return false;
      const published = await sharedBrowserFolderV1().publishPending(path, documentId, generation,
        head => recordGeneratedFolderCatalogV1(head, dataDir, catalogPort), abort.signal);
      if (!published && !abort.signal.aborted) notifyGeneratedFolderPublicationPendingV1();
      return published;
    },
    dispose: () => {
      abort.abort();
      worker.postMessage({ wire: encodeBackboneWorkerRequest({ kind: "close", documentId: LOCAL_CATALOG_CONFIG_SCHEMA, clientInstanceId }) });
      worker.terminate();
    },
  };
}
