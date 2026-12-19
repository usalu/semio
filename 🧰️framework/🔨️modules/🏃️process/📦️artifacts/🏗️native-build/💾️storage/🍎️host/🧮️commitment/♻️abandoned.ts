import { acquireFreshResourceLeaseV1, type ResourceLeaseControl, type ResourceLeaseWriterProofV1 } from "../../../../../🔒️leases/🟦️.ts";
import { appendHostCommitmentJournalV1, hostCommitmentLedgerResourceV1 } from "../../🍎️image/🧮️commitment/🌍️host-ledger/📤️publication.ts";
import type { HostCommitmentStateV1 } from "../../🍎️image/🧮️commitment/🌍️host-ledger/🟦️.ts";

/** 🔑️ The exclusive resource every process holds while it works on one reserved target: the liveness witness of that target's unbound reservation. */
export function hostCommitmentTargetResourceV1(containerUuid: string, targetDigest: string): string {
 return hostCommitmentLedgerResourceV1(containerUuid) + ":target:" + targetDigest;
}

/** ♻️ Releases the unbound reservations whose holder is gone, so a dead process, an abandoned birth or a layout that moved never keeps charging the host: a row is live exactly while its target resource is held, the own target is retired when it asks for another amount, and a bound row is never touched, except the own one when the caller proves its target absent (its image was retired as a leftover, so the backing is gone). Runs under the retained exclusive ledger writer and returns the state after the releases.
 * @see ./🧪️tests/♻️abandoned.test.ts */
export async function reapAbandonedHostCommitmentsV1(input: Readonly<{ directory: string; containerUuid: string; writer: ResourceLeaseWriterProofV1; control: ResourceLeaseControl; state: HostCommitmentStateV1; own: Readonly<{ target: string; bytes: number; absent?: boolean }> }>): Promise<HostCommitmentStateV1> {
 const { directory, containerUuid, writer, control, own } = input;
 let state = input.state;
 for (const row of input.state.rows) {
  if (row.backing !== null && !(own.absent && row.target === own.target)) continue;
  if (row.target === own.target && row.backing === null) {
   if (row.bytes === own.bytes) continue;
   state = appendHostCommitmentJournalV1({ directory, containerUuid, writer, control, event: { type: "released", id: row.id, backing: null } });
   continue;
  }
  if (row.target === own.target) {
   state = appendHostCommitmentJournalV1({ directory, containerUuid, writer, control, event: { type: "released", id: row.id, backing: row.backing } });
   continue;
  }
  let lease;
  try { lease = await acquireFreshResourceLeaseV1({ directory, resource: hostCommitmentTargetResourceV1(containerUuid, row.target), mode: "exclusive", signal: control.signal, control }); }
  catch { control.signal.throwIfAborted(); continue; }
  try { state = appendHostCommitmentJournalV1({ directory, containerUuid, writer, control, event: { type: "released", id: row.id, backing: null } }); }
  finally { lease.release(); }
 }
 return state;
}
