# Darwin Memory Admission Audit

The warning about unreadable available memory comes from the synchronous sampler `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts::createHostAvailableBytesV1`. Its Darwin subprocess is `vm_stat`. The current framework schema allows 2,000 ms for a command and reuses an available-memory result for 5,000 ms. The helper has an explicit unreadable outcome and the repository already has a fixture that expects missing Darwin sampling to return no value. `os.freemem()` on Darwin counts free pages alone and is an unsuitable substitute for the available-memory estimate.

The asynchronous host counters owner, `readHostCountersV1`, separately collects virtual-memory statistics, swap usage, kernel pressure and optional file-table facts. The warden uses this probe and records the raw sample independently. A real Repo read-only capacity run, `20261217T004355444Z-29084-mwwv9v`, emitted the synchronous timeout warning, later waited on rapid swapping and only completed after a capacity grant. The warning therefore does not disable every pressure gate.

The synchronous reader clears its cached result before trying a new sample. An expired healthy result followed by a timeout becomes `undefined` for the next cache window. `🏗️build/🗓️scheduler/💾️store/🟦️.ts::defaultSchedulerHostV1` converts that missing sample to total physical memory as `availableMegabytes`. Its independent budget remains total less the host floor, and it also supplies load and the bounded warden-shedding reading. `createFileSchedulerStoreV1` uses that host sample for real admission transactions. Thus a real scheduling stage treats unknown available memory as the static machine ceiling. The normal Cargo front door separately sends an estimated request to `withHostCapacityV1` in `🏗️build/🌡️host-capacity/🟦️.ts:492`. The available-memory warning cannot by itself establish the outcome of that downstream gate. Exact caller and state-store source was read in `20261217T010054616Z-50545-ehfmxa` and `20261217T010218548Z-51493-o7hl8c`.

## Downstream authorities

The asynchronous gate uses its owned schema-valid sample keyed on host declaration. The normal cache fast path checks age, and a failed refresh may reuse the prior sample by applying `agedHostSampleV1`. Its degraded path raises pressure, marks counters partial, keeps critical pressure and limits admission. There is no explicit same-boot binding in that cache path. The compiler broker independently handles warden pressure and swap growth, then permits ordinary units with unknown available bytes. Strict units require measured room unless the existing alone/calm or own-overrun exception qualifies. No downstream semantics are in scope for the scheduler patch.

## Compatible neutral cases

- A real current sample with sufficient memory remains eligible subject to the existing reserve, claims and pressure rules.
- A synchronous timeout while the separate authoritative queue continues to observe rapid swapping keeps the request queued.
- A timeout and a missing, expired, wrong-host, wrong-boot, or malformed fallback sample cannot establish enough memory for a new grant. The existing bounded wait and caller cancellation govern the result.
- If the admission owner already exposes a current authenticated sample, reuse only its declared freshness window and the same host and boot, and charge intervening grants and the existing reserve. A newer critical-pressure or swap observation takes precedence over an older healthy measurement. A fallback needs an explicit provenance field so the rendered status matches the selected observation.
- Compare selected sample, memory decision, queue state, and cancellation against a SQLite oracle using synthetic timestamps and memory counters. Keep the synchronous reader's existing Darwin, Linux and Windows fixtures. Exercise normal managed command selection with injected probes and no live compiler or intentional pressure.

## Scheduler implementation

The scheduler now keeps an unreadable live sample as null in TypeScript and None in Rust. Both scheduler cores hold positive reservations at the eligibility check until the existing poll obtains a sample. Zero-reservation work still participates in lane and fair-share admission. The scheduler continues existing lifecycle, cancellation and status work while new reservations wait. No other capacity gate changes.

The file-store regression reproduced premature admission at the first unreadable sample in `20261217T010933525Z-59273-ef2mxy`. The repaired TypeScript route and journal suite passed 2 tests and 50 assertions in `20261217T011149828Z-62330-lfz1fv`, which also passed scoped `git diff --check`. The seven schema-validated transitions compare the real file store to an independent SQLite query. The same fixture feeds the native tick tests.

The full live native scheduler command compiled and linked through the producer-selected q7 closure of 12 direct archives and 138 compiler identities. Its actual companion then passed all four tick tests, including the shared unreadable fixture, in `20261217T011829421Z-70126-hwig6i`. Exact compilation exposed a pre-existing mismatch in the public read-only snapshot call in `⌨️command/🦀️.rs`. It now invokes the already-owned `writer::pause_root(env)` before entering the bounded read and passes the resolved path to `writer::live_view`.

The full TypeScript scheduling corpus passed 44 tests and 412 assertions in `20261217T011933550Z-71525-7tptuc`, including 80 seeded comparison cases against the checked-in Python scheduler oracle. The two file-store regressions passed separately. The probe builds live sources with q7 dependencies and leaves the installed Repo binary outside this proof.
