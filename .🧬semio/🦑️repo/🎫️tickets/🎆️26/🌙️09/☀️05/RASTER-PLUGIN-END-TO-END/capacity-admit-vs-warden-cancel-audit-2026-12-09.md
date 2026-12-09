# Capacity Admission vs Warden Cancel Audit, 2026-12-09

Read-only code audit; nothing was run. HC = `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/`.

**Symptom.** Builds admitted with a 3400 MB grant are SIGTERMed (exit 143) by the memory warden. `repo capacity status` showed suspended 6, resumed 5, cancelled 6. Swap was 12 GB. Foreign consumers: Claude 7.5 GB, fseventsd 4.1 GB.

## How admission counts memory
- Available = free + inactive + speculative + max(purgeable, external), plus 50% of compressed memory (`HC/📡️sampling/🦀️.rs:91-92`, `compressedReclaimBasisPoints=5000`).
- Swap contributes at most 1 GB of headroom (`HC/🛡️warden/🟦️.ts:312-317`).
- Unmanaged memory = (total − available) − Σ observed grants (`HC/📏️decision/🦀️.rs:82-88`). It is subtracted from the budget but not from the observed-room check (`HC/📏️decision/🎫️queue/🦀️.rs:174-189`).
- Charges shrink below the reservation for settled, elastic and idle grants (`HC/📏️decision/💳️charge/🦀️.rs`). A settled grant is charged at observed × 1.5 after 15 min.

## Why the warden cancels
- Subjects larger than 1024 MB are never suspended (`warden/🟦️.ts:354`).
- The `cargo` and `stage` kinds can only be cancelled.
- At danger level, victims are ordered by tier, then excess over grant, then megabytes: largest first (`dearer`, line 274).
- After 2 suspensions, or a resume within 120 s, a subject is only cancelled (lines 418-423).
- Granted units are exempt from the unit ceiling (line 342). Their cap is 60% of total (line 341).

## Hypotheses
- **H1 (most likely).** Shrunk charges free budget that a later rustc spike needs, so the next admission over-admits.
  - Fix: charge cargo and retained grants at least their measured per-unit peak, using `HC/🦀️cargo-grant/🟦️.ts:183-215` (`cargoRecordedPeakMegabytesV1`).
  - Fix: no settled shrink below peak + margin.
- **H2.** Foreign memory is under-measured because compressed memory counts at 50% and swap is invisible.
  - Fix: count compressed memory fully for admission, add swap used to unmanaged, and subtract unmanaged from observed room.
- **H3.** A rustc unit above its grant is tier 1, so it is cancelled first. Suspending a process does not free resident memory. The real fix is H1/H2.
- **H4.** The flap limit turns suspension into cancellation.
  - Fix: back off instead of cancelling.
  - Fix: on a cancel, choose the victim that loses the least progress.
- **H5.** Admission continues while subjects are suspended or flapped.
  - Fix: gate new admissions in `queue/🦀️.rs` while any subject is suspended or flapped.
- **H6.** Sampling latency (500 ms / 2000 ms) is a minor factor.
