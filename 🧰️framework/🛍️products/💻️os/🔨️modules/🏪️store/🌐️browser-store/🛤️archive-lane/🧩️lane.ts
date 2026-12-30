import { equalByteArrays } from "../../🧮️bytes/🟦️.ts";
import { decodeDocumentArchiveBytes, DOCUMENT_ARCHIVE_MEMBER_MAXIMUM_BYTES } from "../../../../../../🔨️modules/🪢️wire-contracts/📦️archive/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };

export const ARCHIVE_REFUSAL_HEADER_V1 = "x-semio-archive-refusal";
const VERSION = schema.properties.storageVersion.const;
const MAXIMUM_EPOCH = schema.properties.epoch.maximum;

export type BrowserArchiveIdentityV1 = Readonly<{ pluginId: string; appId: string; documentId: string; name: string }>;
export type BrowserArchiveCatalogEntryV1 = Readonly<{ key: string; schema: string; savedAtMs: number; identity?: BrowserArchiveIdentityV1 }>;

type Document = Readonly<{
  schema: string;
  savedAtMs: number;
  references: readonly string[];
  archive: Uint8Array;
  identity?: BrowserArchiveIdentityV1;
}>;

export type BrowserArchiveRecordV1 = Readonly<{ storageVersion: number; epoch: number; writable: boolean; document: Document | null }>;
type Decision<T> = Readonly<{ value: T; record?: BrowserArchiveRecordV1 }>;
export type BrowserArchiveRecordsV1 = Readonly<{
  read(key: string): Promise<BrowserArchiveRecordV1 | undefined>;
  catalog(): Promise<readonly BrowserArchiveCatalogEntryV1[]>;
  apply<T>(key: string, decide: (current: BrowserArchiveRecordV1 | undefined) => Decision<T>): Promise<T>;
}>;
export type BrowserArchiveMessageV1 = Readonly<{ kind: "changed"; key: string } | { kind: "images"; key: string; hashes: readonly string[] }>;
export type BrowserArchiveLanePortsV1 = Readonly<{
  records: BrowserArchiveRecordsV1;
  withWriter<T>(key: string, run: () => Promise<T>): Promise<T | undefined>;
  publish(message: BrowserArchiveMessageV1): void;
  listen(listener: (message: BrowserArchiveMessageV1) => void): () => void;
  now(): number;
}>;
type Write = Readonly<{ method: "PUT"; body: Uint8Array; schema: string; references: readonly string[]; epoch?: number | undefined }>;
type Writer = Readonly<{ epoch: number; release(): Promise<void> }>;

const refusal = (status: number, code: string) => new Response(null, { status, headers: { [ARCHIVE_REFUSAL_HEADER_V1]: code } });

function admit(archive: Uint8Array): boolean {
  try {
    return decodeDocumentArchiveBytes(archive).members.every(({ envelope_pack }) => envelope_pack.length <= DOCUMENT_ARCHIVE_MEMBER_MAXIMUM_BYTES);
  } catch {
    return false;
  }
}

/** 🛤️ Owns the browser worker's durable reads, fenced writes and post-commit notifications. */
export function createBrowserArchiveLaneV1(ports: BrowserArchiveLanePortsV1) {
  async function claim(key: string): Promise<Writer | undefined> {
    if (key.trim() === "") return undefined;
    const grant = Promise.withResolvers<Writer | undefined>();
    const leave = Promise.withResolvers<void>();
    const holding: Promise<void | undefined> = ports.withWriter(key, async () => {
      const epoch = await ports.records.apply<number | undefined>(key, (current) => {
        if (current && (current.storageVersion !== VERSION || current.epoch >= MAXIMUM_EPOCH)) return { value: undefined };
        const value = (current?.epoch ?? 0) + 1;
        return { value, record: { storageVersion: VERSION, epoch: value, writable: true, document: current?.document ?? null } };
      });
      if (epoch === undefined) return;
      let released: Promise<void> | undefined;
      grant.resolve({ epoch, release: () => released ??= (async () => {
        try {
          await ports.records.apply(key, (current) => current?.storageVersion === VERSION && current.epoch === epoch
            ? { value: undefined, record: { ...current, writable: false } }
            : { value: undefined });
        } finally {
          leave.resolve();
          await holding;
        }
      })() });
      await leave.promise;
    });
    void holding.then(() => grant.resolve(undefined), grant.reject);
    return grant.promise;
  }

  async function request(key: string, write?: Write): Promise<Response> {
    if (key.trim() === "") return refusal(400, "browser-invalid");
    try {
      if (write === undefined) {
        const current = await ports.records.read(key);
        if (current && current.storageVersion !== VERSION) return refusal(409, "browser-newer");
        return current?.document ? new Response(new Uint8Array(current.document.archive)) : new Response(null, { status: 204 });
      }
      if (write.schema.trim() === "" || !admit(write.body)) return refusal(400, "browser-invalid");
      const outcome = await ports.records.apply<"saved" | "unchanged" | "newer" | "conflict">(key, (current) => {
        if (current && current.storageVersion !== VERSION) return { value: "newer" };
        if (!current?.writable || current.epoch !== write.epoch || (current.document && current.document.schema !== write.schema)) return { value: "conflict" };
        const references = [...new Set(write.references)].sort();
        const previous = current.document;
        const identity = previous?.identity;
        if (previous
          && previous.references.length === references.length && previous.references.every((hash, index) => hash === references[index])
          && equalByteArrays(previous.archive, write.body)) {
          return { value: "unchanged" };
        }
        const document = { schema: write.schema, savedAtMs: ports.now(), references, archive: write.body, ...(identity === undefined ? {} : { identity }) };
        return { value: "saved", record: { ...current, document } };
      });
      if (outcome === "newer") return refusal(409, "browser-newer");
      if (outcome === "conflict") return refusal(409, "browser-conflict");
      if (outcome === "saved") ports.publish({ kind: "changed", key });
      return new Response(null, { status: 200 });
    } catch (error) {
      return (error as { name?: string })?.name === "QuotaExceededError" ? refusal(507, "browser-quota") : refusal(500, "browser-failed");
    }
  }

  function watch(key: string, changed: () => void, signal: AbortSignal): void {
    if (signal.aborted) return;
    const release = ports.listen((message) => {
      if (message.kind === "changed" && message.key === key) changed();
    });
    signal.addEventListener("abort", release, { once: true });
    if (signal.aborted) release();
  }

  async function identify(key: string, epoch: number, identity: BrowserArchiveIdentityV1): Promise<Response> {
    if (identity.name.trim() === "" || identity.pluginId === "" || identity.appId === "" || identity.documentId === "") return refusal(400, "browser-invalid");
    try {
      const outcome = await ports.records.apply<"saved" | "newer" | "conflict">(key, (current) => {
        if (current && current.storageVersion !== VERSION) return { value: "newer" };
        if (!current?.writable || current.epoch !== epoch || current.document === null) return { value: "conflict" };
        const known = current.document.identity;
        if (known && (known.pluginId !== identity.pluginId || known.appId !== identity.appId || known.documentId !== identity.documentId)) return { value: "conflict" };
        return { value: "saved", record: { ...current, document: { ...current.document, identity } } };
      });
      if (outcome === "newer") return refusal(409, "browser-newer");
      if (outcome === "conflict") return refusal(409, "browser-conflict");
      ports.publish({ kind: "changed", key });
      return new Response(null, { status: 200 });
    } catch (error) {
      return (error as { name?: string })?.name === "QuotaExceededError" ? refusal(507, "browser-quota") : refusal(500, "browser-failed");
    }
  }

  async function remove(key: string, epoch: number): Promise<Response> {
    try {
      const outcome = await ports.records.apply<"saved" | "newer" | "conflict" | "absent">(key, (current) => {
        if (current && current.storageVersion !== VERSION) return { value: "newer" };
        if (!current?.writable || current.epoch !== epoch) return { value: "conflict" };
        if (current.document === null) return { value: "absent" };
        return { value: "saved", record: { ...current, document: null, writable: false } };
      });
      if (outcome === "newer") return refusal(409, "browser-newer");
      if (outcome === "conflict") return refusal(409, "browser-conflict");
      if (outcome === "absent") return new Response(null, { status: 404 });
      ports.publish({ kind: "changed", key });
      return new Response(null, { status: 200 });
    } catch (error) {
      return (error as { name?: string })?.name === "QuotaExceededError" ? refusal(507, "browser-quota") : refusal(500, "browser-failed");
    }
  }

  async function catalog(): Promise<readonly BrowserArchiveCatalogEntryV1[]> {
    const rows = await ports.records.catalog();
    return rows.flatMap(({ key, schema, savedAtMs, identity }) => identity === undefined ? [] : [{ key, schema, savedAtMs, identity }])
      .sort((left, right) => right.savedAtMs - left.savedAtMs || left.key.localeCompare(right.key));
  }

  function observeCatalog(listener: () => void): () => void {
    return ports.listen(message => { if (message.kind === "changed") listener(); });
  }

  return { claim, request, identify, remove, watch, catalog, observeCatalog, announce(key: string, hashes: readonly string[]) { ports.publish({ kind: "images", key, hashes }); } };
}

export type BrowserArchiveLaneV1 = ReturnType<typeof createBrowserArchiveLaneV1>;
