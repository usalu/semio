/** 🧱️ A stored document is read back only when no step of its history changed more than a bounded number of entries. From
 * the first step beyond that bound on, nothing of the program is written, so the stored copy stays at its last version
 * that opens, and the person is told. */
import { localizedLabelTextV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import { browserBlobStore } from "../../../../../🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import { durableOutbox, type DurableScope, type UnreplayedScope } from "../../../../../🏪️store/👷️worker/📮️hub-outbox/🗄️durable/🟦️.ts";
import { UNREPLAYED_CHANNEL_V1, beyondStorageV1 } from "../../../../../🏪️store/🌐️browser-store/🧱️readable/🟦️.ts";
import contract from "./🔣️.json" with { type: "json" };

export const STORAGE_LIMIT_CONTRACT_V1 = contract;

export type StorageLimitTextV1 = keyof typeof contract.texts;

/** 🗣️ One sentence of the limit in the person's language. */
export const storageLimitTextV1 = (locale: string, text: StorageLimitTextV1): string => localizedLabelTextV1(contract.texts[text], locale);

export { beyondStorageV1 };

export type StorageLimitStateV1 = Readonly<{ reached: boolean; explained: boolean; lost: boolean }>;

let outbox: ReturnType<typeof durableOutbox> | undefined;
function discard(scope: DurableScope | UnreplayedScope): Promise<void> {
  outbox ??= durableOutbox({ factory: indexedDB, blobs: browserBlobStore({ factory: indexedDB }) });
  return outbox.discard(scope);
}

/** 🚧️ The limit of this page: once a program is beyond it, it stays there until the page is loaded anew. */
export function createStorageLimitV1() {
  const beyond = new Set<string>(), unstored = new Set<string>(), listeners = new Set<() => void>();
  let state: StorageLimitStateV1 = { reached: false, explained: false, lost: false }, exporter: (format: string) => void = () => {};
  const publish = (next: StorageLimitStateV1): void => {
    state = next;
    for (const listener of [...listeners]) listener();
  };
  if (typeof BroadcastChannel !== "undefined") {
    const unreplayed = new BroadcastChannel(UNREPLAYED_CHANNEL_V1);
    (unreplayed as { unref?: () => void }).unref?.();
    unreplayed.onmessage = (event: MessageEvent<UnreplayedScope>) => {
      const scope = event.data;
      if (!scope || typeof scope.document !== "string" || typeof scope.user !== "string" || typeof scope.writer !== "string" || !Number.isSafeInteger(scope.through) || scope.through < 1) return;
      if (!state.lost) publish({ ...state, lost: true });
    };
  }
  return Object.freeze({
    snapshot: (): StorageLimitStateV1 => state,
    subscribe(listener: () => void): () => void {
      listeners.add(listener);
      return () => { listeners.delete(listener); };
    },
    storable(program: Readonly<{ pluginId: string }>, instanceId: number, archive: Uint8Array, document?: string): boolean {
      const key = `${program.pluginId}#${instanceId}`;
      if (!beyond.has(key) && beyondStorageV1(archive)) {
        beyond.add(key);
        publish({ ...state, reached: true, explained: false });
      }
      if (beyond.has(key) && document !== undefined) unstored.add(document);
      return !beyond.has(key);
    },
    async forgetUnstored(): Promise<void> {
      for (const document of [...unstored]) await discard({ user: "local", document });
    },
    explained: (): void => publish({ ...state, explained: true }),
    async seen(): Promise<void> {
      if (state.lost) publish({ ...state, lost: false });
    },
    bindExport(next: (format: string) => void): void { exporter = next; },
    export: (format: string): void => exporter(format),
  });
}

/** 🚧️ The storage limit of this page. */
export const storageLimitV1 = createStorageLimitV1();
