import type { ArtifactState } from "../../🧾️document-state/🟦️.ts";
import { emitEvent } from "../../🧾️document-state/🟦️.ts";
import { trackLegacySendV1, TRACKED_LEGACY_SEND_MAXIMUM_V1 } from "../../📬️tracked-legacy-send/🟦️.ts";

type Receipt = Readonly<{ clientInstanceId: string; receiptId: number; status: "applied" | "unavailable" }>;
type Pending = { readonly client: string; finish(applied: boolean): void };
const pending = new WeakMap<ArtifactState, Map<number, Pending>>();
let nextReceipt = 0;
const RECEIPT_TIMEOUT_MS = 30_000;

/** 📤️ Holds mutation proof until the exact renderer confirms that it applied this archive. */
export function publishTrackedArchiveV1(state: ArtifactState, archive: Uint8Array): void {
  const rows = pending.get(state) ?? new Map<number, Pending>();
  pending.set(state, rows);
  const client = state.openClientInstanceId;
  if (state.closed || state.docAbort.signal.aborted) return;
  if (rows.size >= TRACKED_LEGACY_SEND_MAXIMUM_V1 || nextReceipt >= Number.MAX_SAFE_INTEGER) {
    void trackLegacySendV1(state, client, async () => {}, 0).catch(() => {});
    emitEvent(state, { kind: "documentArchiveReplaced", archive });
    return;
  }
  const receiptId = ++nextReceipt;
  let resolve!: () => void, applied = false;
  const settled = new Promise<void>(done => { resolve = done; });
  const finish = (accepted: boolean) => {
    if (!rows.delete(receiptId)) return;
    clearTimeout(timer);
    state.docAbort.signal.removeEventListener("abort", abort);
    applied = accepted;
    resolve();
  };
  const abort = () => finish(false);
  const timer = setTimeout(abort, RECEIPT_TIMEOUT_MS);
  rows.set(receiptId, { client, finish });
  state.docAbort.signal.addEventListener("abort", abort, { once: true });
  void trackLegacySendV1(state, client, () => settled, TRACKED_LEGACY_SEND_MAXIMUM_V1, () => applied).catch(() => {});
  if (state.docAbort.signal.aborted) { finish(false); return; }
  try { emitEvent(state, { kind: "documentArchiveReplaced", archive }, receiptId); }
  catch (error) { finish(false); throw error; }
}

/** 🧾️ Consumes one matching receipt; stale, foreign and repeated replies cannot release another owner. */
export function receiveArchiveApplicationV1(state: ArtifactState, receipt: Receipt): boolean {
  const row = pending.get(state)?.get(receipt.receiptId);
  if (!row || state.closed || state.docAbort.signal.aborted || row.client !== receipt.clientInstanceId || state.openClientInstanceId !== row.client || (receipt.status !== "applied" && receipt.status !== "unavailable")) return false;
  row.finish(receipt.status === "applied");
  return true;
}
