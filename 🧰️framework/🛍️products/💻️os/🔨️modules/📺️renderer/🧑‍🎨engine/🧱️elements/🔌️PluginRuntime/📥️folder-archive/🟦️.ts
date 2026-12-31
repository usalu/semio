/** 📥️ Transfers a sealed folder record to one mounted guest under its exact archive operation. */
import {
  DOCUMENT_ARCHIVE_INGRESS_PAGE_BYTES_V1,
  folderArchiveLoadOperationV1,
  type FolderArchiveLoadKeyV1,
  type FolderArchiveLoadReplyV1,
  type FolderArchiveLoadRequestV1,
} from "../../../../../📡️spr/🧵️channel/📦️archive/🛬️ingress/📥️folder-load/🟦️.ts";

type ArchiveAction = FolderArchiveLoadRequestV1["action"];
type Begin = Extract<ArchiveAction, { kind: "begin" }>;

export type FolderArchiveSourceV1 = Omit<Begin, "kind"> & Readonly<{
  read(offset: number, length: number): Promise<Uint8Array>;
  current(): Promise<boolean>;
}>;

export type FolderArchiveIngressV1 = (
  instance: number, source: FolderArchiveSourceV1, signal: AbortSignal,
  progress?: (received: number, total: number) => void,
) => Promise<bigint>;

type FolderArchiveTransferPortsV1 = Readonly<{
  exchange(request: FolderArchiveLoadRequestV1): Promise<FolderArchiveLoadReplyV1>;
  yieldTurn(): Promise<void>;
}>;

/** 🧾️ Describes the authority the caller must reconcile when a transfer fails mid-flight. */
export class FolderArchiveTransferErrorV1 extends Error {
  readonly key: FolderArchiveLoadKeyV1;
  readonly publishStarted: boolean;
  readonly custodyUnresolved: boolean;

  constructor(cause: unknown, key: FolderArchiveLoadKeyV1, publishStarted: boolean, custodyUnresolved: boolean) {
    super("folder-archive.transfer", { cause });
    this.name = "FolderArchiveTransferErrorV1";
    this.key = key;
    this.publishStarted = publishStarted;
    this.custodyUnresolved = custodyUnresolved;
  }
}

/** 🗃️ Stages a sealed record and hands back the operation that owns its accepted pages. */
export async function transferFolderArchiveV1(
  instance: number,
  sequence: bigint,
  source: FolderArchiveSourceV1,
  signal: AbortSignal,
  ports: FolderArchiveTransferPortsV1,
  progress?: (received: number, total: number) => void,
): Promise<bigint> {
  let key = { instance, sequence, activation: 0n, lifetime: 0n };
  const operation = folderArchiveLoadOperationV1(key);
  if (operation === null) throw new Error("folder-archive.operation");
  let admissionUncertain = false;
  let publishAttempts = 0;
  let firstPublishRefused = false;
  const exchange = async (action: ArchiveAction, abortable: boolean): Promise<FolderArchiveLoadReplyV1> => {
    for (;;) {
      if (abortable) signal.throwIfAborted();
      if (action.kind === "begin") admissionUncertain = true;
      if (action.kind === "publish") publishAttempts++;
      const reply = await ports.exchange({ key, action });
      if (action.kind === "begin") admissionUncertain = false;
      if (reply.kind !== "pending") return reply;
      await ports.yieldTurn();
    }
  };

  try {
    signal.throwIfAborted();
    const admitted = await exchange({ kind: "begin", seal: source.seal, document: source.document, schema: source.schema }, true);
    if (admitted.kind !== "admitted") throw new Error("folder-archive.admission-refused");
    key = { ...key, activation: admitted.activation, lifetime: admitted.lifetime };

    let received = 0;
    while (received < source.seal.bytes) {
      signal.throwIfAborted();
      const length = Math.min(DOCUMENT_ARCHIVE_INGRESS_PAGE_BYTES_V1, source.seal.bytes - received);
      const bytes = await source.read(received, length);
      if (bytes.length !== length) throw new Error("folder-archive.source-extent");
      const end = received + length;
      let offset = received;
      while (offset < end) {
        const reply = await exchange({ kind: "page", offset, bytes: bytes.subarray(offset - received) }, true);
        if (reply.kind !== "received") throw new Error(`folder-archive.page-${reply.kind}: offset ${offset}, length ${end - offset}, extent ${source.seal.bytes}`);
        if (reply.through <= offset || reply.through > end) throw new Error(`folder-archive.frontier: acknowledged ${reply.through}, expected (${offset}, ${end}] of ${source.seal.bytes}`);
        offset = reply.through;
      }
      received = end;
      progress?.(received, source.seal.bytes);
    }

    if ((await exchange({ kind: "finish" }, true)).kind !== "verified") throw new Error("folder-archive.verification-refused");
    if (!(await source.current())) throw new Error("folder-archive.superseded");
    signal.throwIfAborted();
    const published = await exchange({ kind: "publish" }, false);
    if (published.kind !== "submitted") {
      firstPublishRefused = published.kind === "refused" && publishAttempts === 1;
      throw new Error("folder-archive.publish-refused");
    }
    return operation;
  } catch (error) {
    const publishStarted = publishAttempts !== 0;
    let unresolved = admissionUncertain || (publishStarted && !firstPublishRefused);
    if (key.lifetime !== 0n && !unresolved) {
      try {
        unresolved = (await exchange({ kind: "cancel" }, false)).kind !== "closed";
      } catch (cleanup) {
        error = new AggregateError([error, cleanup], "folder-archive.retirement");
        unresolved = true;
      }
    }
    throw new FolderArchiveTransferErrorV1(error, key, publishStarted, unresolved);
  }
}
