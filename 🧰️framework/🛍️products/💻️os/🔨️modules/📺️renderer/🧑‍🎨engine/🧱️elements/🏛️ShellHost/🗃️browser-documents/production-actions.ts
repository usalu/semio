/** 🧭 Routes browser document controls through the shell's retained transfer operations. */
import { localizedLabelTextV1 } from "../📣️replay-refusal/🟦️.ts";
import type { LocalDocument } from "@semio-tech/framework/config/mutations";

/** 🗣️ Gives browser document action failures in the requested language. */
export const browserDocumentActionNoticeV1 = (kind: "missing" | "failed", locale: string): string => localizedLabelTextV1({
  missing: { en: "The saved document is no longer available.", de: "Das gespeicherte Dokument ist nicht mehr verfügbar." },
  failed: { en: "The document could not be opened.", de: "Das Dokument konnte nicht geöffnet werden." },
}[kind], locale);

export type BrowserDocumentOwnerV1 = Readonly<{ pluginId: string; appId: string; instanceId: number }>;
export type BrowserDocumentActionPortsV1 = Readonly<{
  owner(): BrowserDocumentOwnerV1 | null;
  path(): string | null;
  documents(): readonly LocalDocument[];
  documentPath(document: LocalDocument): string;
  open(document: LocalDocument, signal: AbortSignal): Promise<void>;
  create(signal: AbortSignal): Promise<void>;
  show(): void;
  missing(): void;
  failed(error: unknown): void;
  schedule(run: () => Promise<void>): Promise<void>;
  remember?(documentId: string, owner: BrowserDocumentOwnerV1, path: string): void;
}>;

const sameOwner = (a: BrowserDocumentOwnerV1 | null, b: BrowserDocumentOwnerV1 | null): boolean => a !== null && b !== null && a.pluginId === b.pluginId && a.appId === b.appId && a.instanceId === b.instanceId;
const sameDocument = (a: LocalDocument, b: LocalDocument): boolean => a.documentId === b.documentId && a.schema === b.schema && a.storage === b.storage && a.target === b.target && a.admittedAtMs === b.admittedAtMs && a.surface?.pluginId === b.surface?.pluginId && a.surface?.appId === b.surface?.appId;

/** 🎬 Serializes replacements and cancels stale work before a new transfer or shell retirement. */
export function createBrowserDocumentActionsV1(ports: BrowserDocumentActionPortsV1) {
  let active = true, epoch = 0, pending: Promise<void> = Promise.resolve(), controller: AbortController | null = null;
  const cancel = (): void => { epoch++; controller?.abort(); controller = null; };
  const missing = (): void => { cancel(); ports.missing(); ports.show(); };
  const enqueue = (run: (signal: AbortSignal) => Promise<void>): void => {
    if (!active) return;
    controller?.abort();
    const next = new AbortController(), owner = ports.owner(), path = ports.path(), generation = epoch;
    controller = next;
    pending = pending.catch(() => {}).then(() => ports.schedule(async () => {
      if (!active || generation !== epoch || next.signal.aborted || !sameOwner(owner, ports.owner()) || path !== ports.path()) return;
      await run(next.signal);
    })).catch((error: unknown) => { if (!next.signal.aborted && active && generation === epoch) ports.failed(error); }).finally(() => { if (controller === next) controller = null; });
  };
  const currentDocument = (document: LocalDocument): LocalDocument | undefined => {
    const matches = ports.documents().filter((candidate) => candidate.surface !== undefined && sameDocument(candidate, document));
    return matches.length === 1 ? matches[0] : undefined;
  };
  const openDocument = (document: LocalDocument): void => {
    if (!active) return;
    if (currentDocument(document) === undefined) return missing();
    enqueue(async (signal) => {
      const current = currentDocument(document);
      if (current === undefined) return missing();
      await ports.open(current, signal);
    });
  };
  return {
    openRecent(documentId: string): boolean {
      if (!active) return true;
      const owner = ports.owner(), path = ports.path();
      const candidates = ports.documents().filter((document) => document.documentId === documentId);
      const matches = candidates.filter((document) => owner !== null && path !== null && document.surface?.pluginId === owner.pluginId && document.surface.appId === owner.appId && ports.documentPath(document) === path);
      if (matches.length === 1) openDocument(matches[0]!);
      else if (candidates.length === 0 && owner !== null && path !== null && ports.remember) {
        cancel();
        try { ports.remember(documentId, owner, path); return false; }
        catch (error) { ports.failed(error); }
      } else missing();
      return true;
    },
    openDocument,
    create(): void { enqueue(async (signal) => { await ports.create(signal); }); },
    show(): void { if (active) ports.show(); },
    activate(): void { active = true; },
    retire(): void { active = false; cancel(); },
  };
}
