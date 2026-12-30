import { decodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";

type Archive = ReturnType<typeof decodeDocumentArchiveBytes>;

/** 🧬️ The source lease must prevent edits until released, or report a stale revision through current. */
export type FreshHistoryLeaseV1 = Readonly<{ current: () => boolean; release: () => void }>;

/** 📦️ Publication must check current at its durable commit point and reject only if nothing was published. Transfer and release must not throw. */
export type FreshHistoryCopyPortsV1<Receipt> = Readonly<{
  signal: AbortSignal;
  sourceIdentity: string;
  sourceCurrent: () => boolean;
  capture: () => Promise<FreshHistoryLeaseV1>;
  exportFresh: () => Promise<{ port: string; data: Uint8Array } | null>;
  create: () => Promise<number>;
  copy: (instanceId: number, archive: Archive, signal: AbortSignal) => Promise<void>;
  identity: (instanceId: number) => Promise<string | null>;
  attach: (instanceId: number, identity: string) => Promise<Receipt | null>;
  publish: (receipt: Receipt, current: () => boolean, signal: AbortSignal) => Promise<void>;
  close: (receipt: Receipt) => Promise<void>;
  destroy: (instanceId: number) => Promise<void>;
  transfer: (instanceId: number, receipt: Receipt) => void;
}>;

/** 🔓️ Decodes the canonical pk carrier returned by the guest media port. */
export function decodeFreshHistoryCarrierV1(data: Uint8Array): Uint8Array {
  const text = new TextDecoder("utf-8", { fatal: true }).decode(data);
  if (!/^pk:(?:[A-Za-z0-9+/]{4})*(?:[A-Za-z0-9+/]{2}==|[A-Za-z0-9+/]{3}=)?$/.test(text) || text.length === 3) throw new Error("fresh-history.invalid-carrier");
  const encoded = text.slice(3);
  const binary = atob(encoded);
  if (btoa(binary) !== encoded) throw new Error("fresh-history.invalid-carrier");
  return Uint8Array.from(binary, c => c.charCodeAt(0));
}

/** 🆕️ Copies a quiescent source into a distinct instance and transfers it only after durable publication. */
export async function freshHistoryCopyV1<Receipt>(ports: FreshHistoryCopyPortsV1<Receipt>): Promise<{ instanceId: number; identity: string; receipt: Receipt }> {
  const { signal } = ports;
  let lease: FreshHistoryLeaseV1 | undefined;
  let instanceId: number | undefined;
  let receipt: Receipt | null = null;
  let transferred = false;
  const current = () => !signal.aborted && ports.sourceCurrent() && lease !== undefined && lease.current();
  const requireCurrent = () => { signal.throwIfAborted(); if (!current()) throw new Error("fresh-history.source-retired"); };
  try {
    signal.throwIfAborted();
    if (!ports.sourceIdentity || !ports.sourceCurrent()) throw new Error("fresh-history.source-retired");
    lease = await ports.capture();
    requireCurrent();
    const media = await ports.exportFresh();
    requireCurrent();
    if (!media || media.port !== "fresh-history") throw new Error("fresh-history.export-unavailable");
    const archive = decodeDocumentArchiveBytes(decodeFreshHistoryCarrierV1(media.data));
    instanceId = await ports.create();
    requireCurrent();
    await ports.copy(instanceId, archive, signal);
    requireCurrent();
    const identity = await ports.identity(instanceId);
    requireCurrent();
    if (!identity || identity === ports.sourceIdentity) throw new Error("fresh-history.identity-invalid");
    receipt = await ports.attach(instanceId, identity);
    if (receipt === null) throw new Error("fresh-history.attach-failed");
    requireCurrent();
    await ports.publish(receipt, current, signal);
    ports.transfer(instanceId, receipt);
    transferred = true;
    return { instanceId, identity, receipt };
  } finally {
    try {
      if (!transferred && receipt !== null) await ports.close(receipt);
    } finally {
      try { if (!transferred && instanceId !== undefined) await ports.destroy(instanceId); }
      finally { lease?.release(); }
    }
  }
}
