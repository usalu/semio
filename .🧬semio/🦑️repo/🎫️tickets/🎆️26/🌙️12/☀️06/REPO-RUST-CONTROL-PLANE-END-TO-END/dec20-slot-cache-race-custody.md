# Compile Slot and Fleet Cache Recheck Custody

The requested overlap stops at audit. The current compile-slot wait can be cancelled and joined, while the cache recheck and parked fleet claim do not expose the same lifecycle. The serial wait, lookup and restore keep their existing behavior.

## Owned boundaries

| Owner | Current behavior |
| --- | --- |
| `🔒️lock/🟦️.ts:220–250` | `acquireSlotV1` retains FIFO ticket order and its original deadline. Abort rejects the watched wait, stops its ticket heartbeat, removes its ticket and closes its watchers. The scan can return an eligible claim before the next signal check. A caller that cancels at the handoff must join the wait and release a returned claim exactly once. |
| `⏳️admit/🟦️.ts:23–38, 74–84` | The single recheck runs after the wait and claim settlement, using an argumentless Boolean promise. The parking helper resumes the fleet claim on both success and error. The fleet claim's release and reacquisition wait on a timer race in `🛰️fleet/⚙️core.ts:138–157`. The timer does not own the underlying request or an in-flight renewal. |
| `🛰️fleet/⚙️core.ts:114–133` and `🛰️fleet/🟦️.ts:114–133` | `fetchFleetUnitV1` has no caller cancellation input. It installs the action result, marks the key offered and starts an unsignalled `claimSlot` POST. `awaitFleetSettlesV1` drains a set of 600 ms races. Expiry of a race doesn't settle the POST. |
| `🛰️fleet/📥️adopt/🟦️.ts:13–56` | Install accepts a signal for the result and parallel blobs, verifies exact key, slot, platform, digest and output completeness, then writes CAS objects and the local store entry. This signal is only a portion of the callable recheck lifecycle. |
| `🛰️fleet/🌱️seed/🟦️.ts:165–181` and `🛰️fleet/📡️client/🟦️.ts:100–116, 188–198` | The HTTP client already propagates signals through read deadlines. The seed wrapper drops signals for result and blob fallback reads and can record or consume a seed during read. The slot-registration call omits a signal. |
| `📜️core.ts:240–245, 419–425` and `📜️script.ts:240–245, 419–425` | The delayed Boolean indicates a fleet install. The wrapper subsequently runs its existing local restore and input/environment check through `serve`. An unservable installed hit returns through normal compile admission. A fleet installation alone cannot authorize early removal of the FIFO ticket while preserving the original ticket on an exact verification failure. |

## Requirements for a future race

- The cache owner must expose a cancellable operation with one terminal acknowledgement covering result and blob reads, local install and exact local-input validation. It must accurately report whether the commit boundary was crossed. The seeded and unseeded clients must honor the same cancellation contract.
- The positive result must authorize the existing exact restore path without publishing lane artifacts on the losing or cancelled branch. Keep current digest, action/platform, output-completeness and local input and environment checks. A completed install or a successful metadata probe cannot alone win.
- Completion of parked claim work must distinguish a miss, where the normal resume path is needed, from a verified hit or cancellation, where a new claim is unnecessary. Any in-flight owner operation must reach its terminal acknowledgement.
- Once these owner contracts exist, use the authored milestone during the parked compile-slot wait. Keep the same ticket and deadline on cache miss or verifier fault, including the path to the real memory broker. On a hit or external cancel, abort then join the slot wait and release any claim returned during handoff exactly once. On slot completion or external cancellation, stop and join the cache operation before advancing. Preserve the existing short-wait and lost-claim rules.

The current `🧪️tests/🔄️recheck/🟦️.ts` checks the serial post-wait recheck with Boolean stubs. A future scoped fixture and independent neutral oracle should exercise the exact source/view match, unservable install, verifier fault, concurrent hit and handoff, external cancellation, FIFO on miss and no lookup before the milestone. Production source, fixture and deployed processes were unchanged by this audit.

Source was read through the installed Repo light tool. Exact verifier, wrapper and checkout reads are recorded in runs `20261220T151236068Z-52317-tr3xfm`, `20261220T151241084Z-52428-gki0y0`, `20261220T151247680Z-52611-gxvlxp` and `20261220T151257157Z-52874-e8c8d0`.
