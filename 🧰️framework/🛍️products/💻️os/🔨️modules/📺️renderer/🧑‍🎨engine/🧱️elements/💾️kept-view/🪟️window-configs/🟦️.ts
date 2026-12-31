/** 🪟️ The window configs of a document as the engine packs them (layers, style, display and whatever else a window keeps), stored on this device and handed back when the document is opened again. A tab keeps its own; the last tab to change wins the next opening. */
import type { WindowConfigPackEntry } from "@semio-tech/framework/wire-contracts";
import { documentOpeningV1 } from "../../🏛️ShellHost/🛟️browser-recovery/🟦️.ts";
import { KEPT_VIEW_DOCUMENTS } from "../🟦️.ts";

/** 🗄️ Where the packs are kept, by key. */
export type KeptConfigShelfV1 = Readonly<{ get(key: string): Promise<unknown>; put(key: string, value: unknown): Promise<void>; delete(key: string): Promise<void> }>;

/** 🔌️ The engine's own export and restore of one program instance. */
export type KeptConfigProgramV1 = Readonly<{
  readWindowConfigPacks(instanceId: number): Promise<readonly WindowConfigPackEntry[]>;
  loadWindowConfigPack(instanceId: number, entry: WindowConfigPackEntry): Promise<void>;
}>;

const INDEX = "documents";
const keyOf = (document: string): string => `document/${document}`;
const STORE = "configs";
type WindowConfigCapture = "capture" | "changed";

/** 📥️ A settled view action or a declared mixed mutation can persist its window configuration. */
export function keptWindowConfigCaptureV1(kind: string | undefined, writes: readonly string[] | undefined, outcome: string): WindowConfigCapture | null {
  if (outcome !== "applied") return null;
  if (kind === "view") return "capture";
  return kind === "mutation" && writes?.includes("config:{window}") ? "changed" : null;
}

function sameEntries(left: readonly WindowConfigPackEntry[], right: readonly WindowConfigPackEntry[]): boolean {
  return left.length === right.length && left.every((entry, index) => {
    const other = right[index]!;
    return entry.window_id === other.window_id && entry.window_kind_id === other.window_kind_id &&
      entry.envelope_pack.length === other.envelope_pack.length &&
      entry.envelope_pack.every((byte, offset) => byte === other.envelope_pack[offset]);
  });
}

/** 🗃️ The shelf in its own database, `null` where the page may not keep one. */
export function indexedDbKeptConfigShelfV1(factory: IDBFactory | undefined = globalThis.indexedDB): KeptConfigShelfV1 | null {
  if (!factory) return null;
  const run = async (mode: IDBTransactionMode, body: (store: IDBObjectStore) => IDBRequest): Promise<unknown> => {
    const database = await new Promise<IDBDatabase>((resolve, reject) => {
      const opening = factory.open("semio-window-configs", 1);
      opening.onupgradeneeded = () => void opening.result.createObjectStore(STORE);
      opening.onsuccess = () => resolve(opening.result);
      opening.onerror = () => reject(opening.error);
    });
    try {
      return await new Promise((resolve, reject) => {
        const transaction = database.transaction(STORE, mode);
        const pending = body(transaction.objectStore(STORE));
        transaction.oncomplete = () => resolve(pending.result);
        transaction.onabort = () => reject(transaction.error);
      });
    } finally {
      database.close();
    }
  };
  return {
    get: (key) => run("readonly", (store) => store.get(key)),
    put: async (key, value) => void (await run("readwrite", (store) => store.put(value, key))),
    delete: async (key) => void (await run("readwrite", (store) => store.delete(key))),
  };
}

const isEntry = (value: unknown): value is WindowConfigPackEntry => {
  const entry = value as Partial<WindowConfigPackEntry> | null;
  return typeof entry === "object" && entry !== null && typeof entry.window_id === "string" && typeof entry.window_kind_id === "string" && ArrayBuffer.isView(entry.envelope_pack);
};

/** 📦️ Keeps and restores the packs. `documentOf` names the document an instance shows now; a document without an identity is captured once it gets one, and what the person set in a window before that outlives the restore. Every failure is silent for the person. */
export function createKeptWindowConfigsV1(shelf: KeptConfigShelfV1 | null = indexedDbKeptConfigShelfV1(), opening: Pick<typeof documentOpeningV1, "get"> = documentOpeningV1) {
  const held = new Map<string, readonly WindowConfigPackEntry[]>();
  const pending = new WeakMap<KeptConfigProgramV1, Map<number, { next: (() => Promise<void>) | null }>>();
  const unnamed = new WeakMap<KeptConfigProgramV1, Set<number>>();
  let lane: Promise<unknown> = Promise.resolve();
  const quietly = <T>(work: () => Promise<T>): Promise<T | undefined> => {
    const next = lane.then(work).catch((error: unknown) => void console.debug("[os-shell] window settings not kept", error));
    lane = next;
    return next;
  };
  const listed = async (): Promise<string[]> => {
    const index = await shelf!.get(INDEX);
    return Array.isArray(index) ? index.filter((entry): entry is string => typeof entry === "string") : [];
  };
  const remember = (document: string, entries: readonly WindowConfigPackEntry[]): void => {
    held.delete(document);
    held.set(document, entries);
    if (held.size > KEPT_VIEW_DOCUMENTS) held.delete(held.keys().next().value!);
  };
  const store = async (document: string, entries: readonly WindowConfigPackEntry[]): Promise<void> => {
    remember(document, entries);
    await shelf!.put(keyOf(document), entries);
    const index = await listed();
    if (index[0] === document) return;
    const next = [document, ...index.filter((entry) => entry !== document)];
    for (const evicted of next.slice(KEPT_VIEW_DOCUMENTS)) {
      await shelf!.delete(keyOf(evicted));
      held.delete(evicted);
    }
    await shelf!.put(INDEX, next.slice(0, KEPT_VIEW_DOCUMENTS));
  };
  /** 🧷️ The captured packs, together with the kept ones of window kinds this program does not have: the editor and the viewer of a document keep theirs side by side. */
  const beside = async (document: string, entries: readonly WindowConfigPackEntry[], mode: WindowConfigCapture): Promise<readonly WindowConfigPackEntry[] | null> => {
    const kept = held.get(document) ?? (await shelf!.get(keyOf(document)));
    const previous = Array.isArray(kept) ? kept.filter(isEntry) : [];
    const others = previous.filter((entry) => !entries.some((own) => own.window_kind_id === entry.window_kind_id));
    const next = [...others, ...entries];
    return mode === "changed" && sameEntries(previous, next) ? null : next;
  };
  const cancel = (program: KeptConfigProgramV1, instanceId: number): void => {
    const running = pending.get(program)?.get(instanceId);
    if (running) running.next = null;
  };
  const touch = (program: KeptConfigProgramV1, instanceId: number, documentOf: () => string | null, mode: WindowConfigCapture = "capture"): void => {
    if (shelf === null || opening.get() !== null) return;
    const document = documentOf();
    if (document === null) return void (unnamed.get(program) ?? unnamed.set(program, new Set()).get(program)!).add(instanceId);
    const current = (): boolean => opening.get() === null && documentOf() === document;
    const capture = async () => {
      if (!current()) return;
      const entries = await program.readWindowConfigPacks(instanceId);
      if (!current()) return;
      const next = await beside(document, entries.map((entry) => ({ ...entry, envelope_pack: Uint8Array.from(entry.envelope_pack) as unknown as readonly number[] })), mode);
      if (current() && next !== null) await store(document, next);
    };
    const instances = pending.get(program) ?? pending.set(program, new Map()).get(program)!;
    const existing = instances.get(instanceId);
    if (existing) { existing.next = capture; return; }
    const state: { next: (() => Promise<void>) | null } = { next: capture };
    instances.set(instanceId, state);
    const schedule = (): void => {
      void quietly(async () => {
        const next = state.next;
        state.next = null;
        try {
          await next?.();
        } finally {
          if (state.next) schedule();
          else instances.delete(instanceId);
        }
      });
    };
    schedule();
  };
  return {
    touch,
    named(program: KeptConfigProgramV1, instanceId: number, documentOf: () => string | null): void {
      if (opening.get() === null && documentOf() !== null && unnamed.get(program)?.delete(instanceId)) touch(program, instanceId, documentOf);
    },
    async restore(program: KeptConfigProgramV1, instanceId: number, document: string, signal?: AbortSignal): Promise<void> {
      if (shelf === null || signal?.aborted) return;
      cancel(program, instanceId);
      const moved = unnamed.get(program)?.delete(instanceId) === true;
      await quietly(async () => {
        if (signal?.aborted) return;
        const kept = held.get(document) ?? (await shelf.get(keyOf(document)));
        if (signal?.aborted) return;
        const entries = Array.isArray(kept) ? kept.filter(isEntry) : [];
        const own = moved ? await program.readWindowConfigPacks(instanceId) : [];
        for (const entry of entries) {
          if (signal?.aborted) return;
          if (own.some((set) => set.window_id === entry.window_id && set.window_kind_id === entry.window_kind_id)) continue;
          try {
            await program.loadWindowConfigPack(instanceId, entry);
          } catch (error) {
            console.debug("[os-shell] a kept window setting is not for this program", entry.window_kind_id, error);
          }
        }
        if (signal?.aborted) return;
        remember(document, entries);
        if (!moved) return;
        const present = await program.readWindowConfigPacks(instanceId);
        if (signal?.aborted) return;
        const next = await beside(document, present.map((entry) => ({ ...entry, envelope_pack: Uint8Array.from(entry.envelope_pack) as unknown as readonly number[] })), "capture");
        if (!signal?.aborted && next !== null) await store(document, next);
      });
    },
    async forget(document: string): Promise<void> {
      held.delete(document);
      if (shelf === null) return;
      await quietly(async () => {
        await shelf.delete(keyOf(document));
        await shelf.put(INDEX, (await listed()).filter((entry) => entry !== document));
      });
    },
  };
}

export const keptWindowConfigsV1 = createKeptWindowConfigsV1();
