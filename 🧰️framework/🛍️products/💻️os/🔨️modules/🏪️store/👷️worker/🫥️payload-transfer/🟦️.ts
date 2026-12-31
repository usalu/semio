/** 🫥️ Moves the blobs of referenced payloads: stored in the space before the batch that names them is submitted, fetched and
 * verified before a batch that names them is applied. Stored blobs are not sent again, so an interrupted upload resumes. */
import {
  payloadReferences,
  PayloadReferenceRefusal,
  restorePayloads,
  type PayloadReference,
} from "../../../../../../🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🫥️payload-reference/🟦️.ts";
import type { ExactWireMutationEnvelope } from "../../../../../../🔨️modules/📡️replication/🔖️sync-protocol/🟦️.ts";
import { blake3Hex } from "../../../../../../🔨️modules/🔏️hash/🟦️.ts";

export const PAYLOAD_RETRY_MIN_MS = 500;
export const PAYLOAD_RETRY_MAX_MS = 10_000;
/** 🚫️ Answers that no retry can change. */
const FINAL_STATUSES: readonly number[] = [400, 403, 413];

export type PayloadStore = Readonly<{
  holds(hash: string): Promise<boolean>;
  store(hash: string, bytes: Uint8Array): Promise<void>;
  load(hash: string): Promise<Uint8Array | undefined>;
}>;

export type PayloadProgress = Readonly<{ completed: number; total: number; completedBytes: number; totalBytes: number; waiting: boolean }>;

export type PayloadControl = Readonly<{ current(): boolean; paused(): boolean; progress(progress: PayloadProgress): void; pause(milliseconds: number): Promise<void> }>;

export class PayloadStoreRefusal extends Error {
  readonly status: number;

  constructor(status: number) {
    super(`payload store refused with status ${status}`);
    this.status = status;
    this.name = "PayloadStoreRefusal";
  }
}

export type PayloadResponse = Readonly<{ ok: boolean; status: number; arrayBuffer?(): Promise<ArrayBuffer> }>;

/** 🛰️ The space's content-addressed blob routes behind one authenticated request function. */
export function hubPayloadStore(spaceId: string, request: (path: string, init: RequestInit) => Promise<PayloadResponse>): PayloadStore {
  const path = (hash: string): string => `/spaces/${encodeURIComponent(spaceId)}/blobs/${hash}`;
  const refused = (status: number): Error => (FINAL_STATUSES.includes(status) ? new PayloadStoreRefusal(status) : new Error(`payload store status ${status}`));
  return {
    async holds(hash) {
      const response = await request(path(hash), { method: "HEAD" });
      if (response.ok) return true;
      if (response.status === 404) return false;
      throw refused(response.status);
    },
    async store(hash, bytes) {
      const response = await request(path(hash), { method: "PUT", headers: { "content-type": "application/octet-stream" }, body: bytes as BodyInit });
      if (!response.ok) throw refused(response.status);
    },
    async load(hash) {
      const response = await request(path(hash), { method: "GET" });
      if (response.status === 404) return undefined;
      if (!response.ok) throw refused(response.status);
      if (!response.arrayBuffer) throw new Error("payload store response has no binary body reader");
      return new Uint8Array(await response.arrayBuffer());
    },
  };
}

/** 🔁️ Repeats one step until it answers, the owner is retired (`undefined`) or the store refuses for good; a paused transfer
 * asks nothing until it is resumed. */
async function attempted<Value>(control: PayloadControl, waiting: () => void, step: () => Promise<Value | undefined>): Promise<Value | undefined> {
  let delay = PAYLOAD_RETRY_MIN_MS;
  while (control.current()) {
    if (control.paused()) {
      await control.pause(PAYLOAD_RETRY_MIN_MS);
      continue;
    }
    try {
      const value = await step();
      if (value !== undefined) return control.current() ? value : undefined;
    } catch (error) {
      if (error instanceof PayloadStoreRefusal || error instanceof PayloadReferenceRefusal) throw error;
    }
    waiting();
    await control.pause(delay);
    delay = Math.min(delay * 2, PAYLOAD_RETRY_MAX_MS);
  }
  return undefined;
}

/** 📤️ Every blob durable in the store; `false` when the owner was retired before that. */
export async function uploadPayloads(store: PayloadStore, blobs: ReadonlyMap<string, Uint8Array>, control: PayloadControl): Promise<boolean> {
  let completed = 0;
  let completedBytes = 0;
  const totalBytes = [...blobs.values()].reduce((sum, bytes) => sum + bytes.byteLength, 0);
  const report = (waiting: boolean): void => control.progress({ completed, total: blobs.size, completedBytes, totalBytes, waiting });
  report(false);
  for (const [hash, bytes] of blobs) {
    const stored = await attempted(control, () => report(true), async () => {
      if (!(await store.holds(hash))) await store.store(hash, bytes);
      return true;
    });
    if (stored === undefined) return false;
    completed += 1;
    completedBytes += bytes.byteLength;
    report(false);
  }
  return true;
}

/** 📥️ The verified bytes of every reference; `undefined` when the owner was retired before that. A blob the store does not hold
 * yet is waited for; bytes that are not the named ones are refused. */
export async function fetchPayloads(store: PayloadStore, references: readonly PayloadReference[], control: PayloadControl): Promise<ReadonlyMap<string, Uint8Array> | undefined> {
  const blobs = new Map<string, Uint8Array>();
  let received = 0;
  const totalBytes = references.reduce((sum, reference) => sum + reference.length, 0);
  const report = (waiting: boolean): void => control.progress({ completed: blobs.size, total: references.length, completedBytes: received, totalBytes, waiting });
  report(false);
  for (const { hash, length } of references) {
    const bytes = await attempted(control, () => report(true), async () => {
      const loaded = await store.load(hash);
      if (loaded === undefined) return undefined;
      if (loaded.byteLength !== length) throw new PayloadReferenceRefusal("length");
      if (blake3Hex(loaded) !== hash) throw new PayloadReferenceRefusal("hash");
      return loaded;
    });
    if (bytes === undefined) return undefined;
    blobs.set(hash, bytes);
    received += bytes.byteLength;
    report(false);
  }
  return blobs;
}

/** 🧷️ A received batch with every payload back inline, except in rows this replica already holds; `undefined` when the owner was
 * retired while blobs were still missing, so nothing of the batch counts as received. */
export async function restoreReferencedBatch(
  store: PayloadStore,
  rows: readonly ExactWireMutationEnvelope[],
  held: (mutationId: string) => boolean,
  control: PayloadControl,
): Promise<readonly ExactWireMutationEnvelope[] | undefined> {
  const fresh = rows.filter((row) => !held(row.mutation_id));
  const blobs = await fetchPayloads(store, payloadReferences(fresh), control);
  if (blobs === undefined) return undefined;
  return rows.map((row) => (held(row.mutation_id) ? row : restorePayloads(row, blobs)));
}
