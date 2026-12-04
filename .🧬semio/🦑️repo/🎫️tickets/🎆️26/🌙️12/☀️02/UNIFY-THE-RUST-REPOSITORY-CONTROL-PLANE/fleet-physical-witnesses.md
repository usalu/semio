# Fleet Rates and Worker View Witnesses

Sixteen live origins exposed eighty metric files totalling roughly 295 MB. The minute tier alone held about 81 MB of rate input. The sequential physical diagnostic spent 9.1–11.5 s on headers and metadata during shared store contention. The first repeated observation found nine unchanged minute-tier files, while the next found eight. Worker view records accounted for a further 7 MB across sixteen live origins.

## Observation ownership

The Rust rates reader now uses a machine-local witness for the expensive minute ring. It verifies the current source identity, size, modification time and change time before returning a cached ring, and checks the physical source again before publishing a new witness. It still runs the original ring reader on those bytes, which validates the ring extent and row stamps and recalculates the rolling windows for the requested time. The other tiers retain the live reader. A missing, changed or unsuitable source is never substituted from a previous observation.

The Rust worker view reader records multiset path counts only after checking both view bodies against their attested SHA-256 digests. A later read reuses those verified counts only while both attestation digests and physical revisions still match. When one peer changes, the reference lines are read on demand and shared across the recomputed comparisons. The fleet status presenter receives only counts. TypeScript retains the canonical origin and retirement selection, the journal-based verdict, and an independent projection for verification. A missing or mismatching member stays unavailable. A failed observer marks the source incomplete while retaining previously published readiness rows.

Each witness collection has twenty-four fixed slots. The minute ring witness holds at most eight MiB of source data per slot. The view reader applies the same source byte bound and records only a small receipt per slot. They are machine-local derived observations stored outside the shared source. Publication is atomic, and a disconnected or cancelled worker cannot publish an unfinished mirror. No active external services were restarted.

## Focused proof

The independent Python ring fixture checks exact counts, three warm reuses, backwards-clock window recomputation, same-size edits with restored mtime, and removal. The Python `Counter` view oracle checks duplicate lines, UTF-8 paths, edits and deletion, an unavailable peer, and actual verified reuse. The native metrics golden tests passed six cases, including exact TypeScript series fixtures, overwritten headers, and torn rows. Twenty-four filtered fleet, rates, attestation and worker tests also passed. The existing macOS integrated debug CLI passed both private process contracts.

## Live isolated source measurements

The first optimized A/B held the same requested window and used the same mounted store. Both complete paired trials reported all sixteen origins. The older reader took 1.910 and 2.058 s. The optimized minute witness took 1.140 and 1.015 s and reused thirteen rings in each complete trial. The other two pairs both had deadline-bound origins, and the witness preserved partial progress. The two complete trials establish the reduction in physical replay under those sampled conditions; they do not establish a fleet status wall-time guarantee.

The first optimized binary used raw local view copies. The subsequent portable cut stores only verified count receipts, so a warm witness skips rehashing and diffing unchanged view bodies. The portable rates reader also opens tiers lazily and stops when the valid coverage already reaches the beginning of the requested longest window. A separate deterministic golden case proved that a one-second window opens only its fine tier and returns the expected rounded count. Seven Rust golden tests passed. The Windows GNU compile check passed, and the projected Windows CLI source audit reported 192 files, 2,991,248 bytes, and 18,317 active lines within its limits.

## Installed public entry

The installed stable dispatcher selected optimized SHA-256 `783bf76d0e3b827bb5a897cddfd0982cf6a347ad6882be0b35d0468008c81383`. Both independent native process fixtures and the full 47-case Bun fleet suite passed on that release. Three default and three detailed invocations all displayed sixteen worker rows. One default run completed every reader at 4.895 s. Two detail runs completed every reader at 3.294 and 4.210 s. Warm wall medians were 4.646 s default and 4.705 s detail. The other results explicitly reported the backlog, workers or rates deadlines.

The signed cache extension was absent in all six installed samples. Its independently resolved, published endpoint returned `ECONNRESET` for the established status and sample requests and also for its health endpoint, while the separately signed scheduler remained available. The outer fleet source currently counts its scheduler response as a source success even when those optional cache projections are missing, so these runs do not establish full signed-cache coverage. Earlier live runs recorded working signed cache data in the same protected route. No external service was restarted or reconfigured.

Readiness and tree observation remain the slowest physical owners on successful installed samples. The next performance step is to eliminate duplicate reads of published attestation inputs and distinguish verified cached state from remote-source failure. The one-second full-report target remains open.
