/** 🏷️ App channel codec primitives: the media export handle wire, the exact media export frame, the document identity assertion and the command and frame tag tables. */

import { readStr, readVarintU64, readVarintU64Exact, writeStr, writeVarintU64, writeVarintU64Exact } from "../../📡️replication/📦️packages/🟦️typescript/🟦️.ts";
import { type AppDocumentIdentity, type MediaExportHandle } from "../../🪢️wire-contracts/🟦️.ts";

//#region 🔖️AppChannelCodec
//#region 🔖️Codec
/** 🪪️ Serializes media ownership without rounding its u64 revision lanes. */
export function writeMediaExportHandle(out: number[], handle: MediaExportHandle): void {
  if (!Number.isInteger(handle.app_instance_id) || handle.app_instance_id < 0 || handle.app_instance_id > 0xffffffff) throw new Error("media export: invalid app instance");
  writeVarintU64(out, handle.app_instance_id);
  writeStr(out, handle.parent_document_id);
  writeVarintU64Exact(out, handle.operation_id);
  writeVarintU64Exact(out, handle.base_revision);
  writeVarintU64Exact(out, handle.generation);
}

/** 🎫️ Reads the exact media authority shared with the Rust channel. */
export function readMediaExportHandle(bytes: Uint8Array, pos: [number]): MediaExportHandle {
  const app_instance_id = readVarintU64(bytes, pos);
  if (app_instance_id > 0xffffffff) throw new Error("media export: invalid app instance");
  return { app_instance_id, parent_document_id: readStr(bytes, pos), operation_id: readVarintU64Exact(bytes, pos), base_revision: readVarintU64Exact(bytes, pos), generation: readVarintU64Exact(bytes, pos) };
}

/** 📏️ Maximum bytes one projection capture page may request or carry; twin of Rust `PROJECTION_CAPTURE_PAGE_MAXIMUM_BYTES`. */
export const PROJECTION_CAPTURE_PAGE_MAXIMUM_BYTES = 65_536;
/** 🔑️ Bytes of one exact projection receipt. */
export const PROJECTION_RECEIPT_BYTES = 32;
/** 🚦️ Highest projection capture state: 0 pending, 1 running, 2 ready, 3 cancelled, 4 fault. */
export const PROJECTION_CAPTURE_STATE_MAXIMUM = 4;

function projectionBytes(value: readonly number[], what: string): void {
  if (!value.every((byte) => Number.isInteger(byte) && byte >= 0 && byte <= 255)) throw new Error(`projection capture: ${what} must be bytes`);
}

/** 🔑️ Writes a receipt as four little-endian u64 varint words, the Rust `projection_receipt_words` layout. */
export function writeProjectionReceipt(out: number[], receipt: readonly number[]): void {
  if (receipt.length !== PROJECTION_RECEIPT_BYTES) throw new Error("projection capture: receipt must be exactly 32 bytes");
  projectionBytes(receipt, "receipt");
  for (let word = 0; word < 4; word += 1) writeVarintU64Exact(out, receipt.slice(word * 8, word * 8 + 8).reduce((value, byte, index) => value | (BigInt(byte) << BigInt(index * 8)), 0n));
}

/** 🔑️ Reads the four receipt words back into the exact 32 bytes. */
export function readProjectionReceipt(bytes: Uint8Array, pos: [number]): number[] {
  const receipt: number[] = [];
  for (let word = 0; word < 4; word += 1) {
    const value = readVarintU64Exact(bytes, pos);
    for (let index = 0n; index < 8n; index += 1n) receipt.push(Number((value >> (index * 8n)) & 255n));
  }
  return receipt;
}

/** 🧾️ Refuses a page size outside `1..=65536`. */
export function assertProjectionPageSize(maximum: number): void {
  if (!Number.isInteger(maximum) || maximum < 1 || maximum > PROJECTION_CAPTURE_PAGE_MAXIMUM_BYTES) throw new Error("projection capture: page size is outside its exact 1..=65536 bound");
}

/** 🧾️ Refuses a status whose receipt or fault its state forbids: ready carries exactly the receipt, fault only a detail, the rest nothing. */
export function assertProjectionStatus(state: number, receipt: readonly number[], fault: readonly number[]): void {
  projectionBytes(receipt, "receipt");
  projectionBytes(fault, "fault");
  const admissible = state === 2 ? receipt.length === PROJECTION_RECEIPT_BYTES && fault.length === 0 : state === 4 ? receipt.length === 0 : Number.isInteger(state) && state >= 0 && state < 4 && receipt.length === 0 && fault.length === 0;
  if (!admissible) throw new Error("projection capture: state, receipt and fault disagree");
}

/** 🧾️ Refuses a page above its bound or empty without ending the capture. */
export function assertProjectionPage(data: readonly number[], terminal: boolean): void {
  projectionBytes(data, "page");
  if (data.length > PROJECTION_CAPTURE_PAGE_MAXIMUM_BYTES || (data.length === 0 && !terminal)) throw new Error("projection capture: page exceeds its bound or is empty without ending");
}

/** 📏️ Media messages consume their complete declared frame. */
export function exactMediaExportFrame<T>(bytes: Uint8Array, pos: [number], value: T): T {
  if (pos[0] !== bytes.length) throw new Error("media export: trailing frame bytes");
  return value;
}

export const MEDIA_EXPORT_STATES = ["running", "complete", "cancelled", "failed"] as const;

export function assertAppDocumentIdentity(identity: AppDocumentIdentity): void {
  if (typeof identity.base_revision !== "bigint" || identity.base_revision < 0n || identity.base_revision > 0xffff_ffff_ffff_ffffn || !Number.isSafeInteger(identity.app_instance_id) || identity.app_instance_id < 0 || identity.app_instance_id > 0xffff_ffff || (identity.parent_document_id !== null && (typeof identity.parent_document_id !== "string" || identity.parent_document_id.length === 0 || [...identity.parent_document_id].length > 512))) throw new Error("document identity: invalid owner");
}

export const APP_COMMAND_TAGS = {
  ConfigCommand: 0, Command: 1, CommandText: 2, ContextMenu: 3, ArtifactCommand: 4, ApplyEnvelopes: 5,
  ReadDocument: 7, LoadConfig: 8, ReadConfig: 9, MediaIn: 10, MediaOut: 11,
  MediaFingerprint: 12, PureCommand: 13, LoadChildren: 14, ReadChildren: 15, ReadHistory: 16,
  transactionPrepare: 17, transactionCommit: 18, transactionRollback: 19, transactionUndo: 20, transactionRedo: 21,
  openArtifact: 22, setDefaultApp: 23, clearDefaultApp: 24,
  setMergePolicy: 25, resolveConflict: 26, readConflicts: 27,
  presence: 28, LocalInteractionQuery: 29, LoadWindowConfig: 30, ReadWindowConfigs: 31, LoadDocumentArchive: 32, ReadDocumentArchive: 33,
  PollDocumentArchiveLoad: 34, CancelDocumentArchiveLoad: 35, AcknowledgeDocumentArchiveLoad: 36,
  SubmitMediaExport: 37, PollMediaExport: 38, CancelMediaExport: 39, TakeMediaExportChunk: 40, ReadDocumentIdentity: 41, ReadChildHeads: 42, MergeDocumentArchive: 43,
  InspectDocumentArchive: 53, CopyDocumentArchive: 52, BeginProjectionCapture: 44, PollProjectionCapture: 45, ReadProjectionCapturePage: 46, CancelProjectionCapture: 47, AcknowledgeProjectionCapture: 48,
  ReadDraft: 49, ApplyViewOps: 50, ReadState: 51, ReplayCoverage: 54,
} as const;
export const APP_FRAME_TAGS = {
  Done: 0, Invocation: 1, DocumentChanged: 2, Document: 3,
  Config: 4, ConfigChanged: 5, ContextMenu: 6, Media: 7, MediaFingerprint: 8, Error: 9, Emit: 10, Draft: 11, Children: 12, Ephemeral: 13, HistorySnapshot: 14,
  transactionProposal: 15, transactionPrepared: 16, transactionCommitted: 17, transactionRolledBack: 18,
  MergeReport: 19, Conflicts: 20, UiPatch: 21, UiSnapshotEnd: 22, LocalInteractionQuery: 23, WindowConfigs: 24, OperationCompleted: 25, DocumentArchive: 26, DocumentArchiveLoad: 27,
  MediaExportSubmitted: 28, MediaExportStatus: 29, MediaExportChunk: 30, DocumentIdentity: 31, ChildHeads: 32, ProjectionCaptureStatus: 33, ProjectionCapturePage: 34, State: 35, ReplayCoverage: 36,
} as const;
//#endregion 🔖️Codec
//#endregion 🔖️AppChannelCodec
