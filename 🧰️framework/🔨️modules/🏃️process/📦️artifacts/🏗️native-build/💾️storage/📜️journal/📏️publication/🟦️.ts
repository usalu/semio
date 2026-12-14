import {
  nativeStorageEventV1,
  nativeStorageStateV1,
  nativeStorageUsedBytesV1,
  type NativeStorageAllocationV1,
  type NativeStorageEventV1,
  type NativeStorageStateV1,
} from "../🟦️.ts";

type PublicationRequoteRequest = Readonly<{
  id: string;
  owner: string;
  capacityBytes: number;
  maximumArtifactBytes: number;
  debitPersistentState: boolean;
}>;

type PublicationRequote = Readonly<{
  expectedSequence: number;
  allocation: NativeStorageAllocationV1;
  bytes: number;
  event?: NativeStorageEventV1;
}>;

/** 📏️ Plans a re-quote against the actual journal projection without granting append authority. */
export function planNativePublicationRequoteV1(
  state: NativeStorageStateV1,
  request: PublicationRequoteRequest,
): PublicationRequote {
  const { id, owner, capacityBytes, maximumArtifactBytes, debitPersistentState } = request;
  if (!Number.isSafeInteger(capacityBytes) || capacityBytes <= 0 ||
      !Number.isSafeInteger(maximumArtifactBytes) || maximumArtifactBytes <= 0 ||
      maximumArtifactBytes > capacityBytes) {
    throw Error("Invalid native publication ceiling");
  }

  nativeStorageEventV1(nativeStorageStateV1(), { type: "checkpoint", state }, capacityBytes);
  const rows = state.allocations.filter(row => row.owner === owner);
  const allocation = rows[0];
  if (rows.length !== 1 || allocation.id !== id || allocation.kind !== "artifact-publication" ||
      allocation.phase !== "committed" || allocation.funding || allocation.child) {
    throw Error("Exact unfunded committed native publication required");
  }

  const persistentDebit = debitPersistentState
    ? state.allocations.filter(row => row.kind === "persistent-state").reduce((sum, row) => sum + row.bytes, 0)
    : 0;
  const bytes = maximumArtifactBytes - persistentDebit;
  const available = capacityBytes - (nativeStorageUsedBytesV1(state) - allocation.bytes);
  if (bytes <= 0 || bytes > available) throw Error("Native publication quote exceeds available capacity");
  const expectedSequence = state.sequence;
  if (bytes === allocation.bytes) return { expectedSequence, allocation, bytes };

  const event: NativeStorageEventV1 = {
    type: bytes > allocation.bytes ? "regrown" : "rebudgeted",
    expectedSequence,
    allocation,
    bytes,
  };
  nativeStorageEventV1(state, event, capacityBytes);
  return { expectedSequence, allocation, bytes, event };
}
