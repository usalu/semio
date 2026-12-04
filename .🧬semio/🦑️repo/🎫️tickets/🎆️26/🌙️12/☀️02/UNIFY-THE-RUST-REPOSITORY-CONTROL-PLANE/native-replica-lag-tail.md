# Native Replica Lag Tail

The supported public fleet status action now reads the canonical replica lag tail through the native repository executable. The TypeScript attestation and flat-head readers retain ownership of which replica is furthest behind and the resulting ordered range plan. Rust validates that closed plan, reads the published journal extent in each range, validates event shape and forwards the ordered paths for the existing watch-policy attribution. The plan carries the exact per-source start cursor and published head byte boundary. The reader does not consume uncommitted bytes, include the worst replica’s own source, or coerce a missing or corrupt segment into an empty success.

The native observer prefetches up to four origins with bounded per-origin channels. It emits path frames in canonical order and stops at the watch policy’s 50,000-event cap. The fleet reader publishes the backlog counts as soon as the head and attestation plan completes. Journal attribution follows on successful completion. Existing per-source deadlines and cancellation terminate the owned child; no fleet or external server restart was needed.

## Verification

The retained `verify-native-replica-tail.py` fixture compares the typed worker’s paths against Python’s standard JSON parser. It covers byte cursors, uncommitted tails, range ordering, UTF-8 paths, invalid input scope, missing segments, unsupported event versions, and a 50,000-event cap with a later missing segment. The macOS optimized worker cancelled after its first writable frame in 2 ms. The Windows GNU compile check passed. The full Bun fleet status suite passed all 47 tests, including bilingual error and scoped projection coverage. The Windows path was cross-checked, with no Windows kernel run in this slice.

The retained `compare-replica-tail.ts` oracle feeds the same live head and cursor plan into the TypeScript journal and the optimized native reader. All three complete runs matched each individual path and its order, with about 21,443 paths and 16 attested origins per run. Standalone medians were 902 ms for the TypeScript reference and 1,039 ms for the optimized native worker. That three-sample comparison does not establish a standalone speedup on the contended store.

## Public behavior

The optimized public test used four default and four detailed reports on the real checkout. In the warm samples, full default completion was 2.978 s median and detailed completion was 3.453 s median. All four default reports completed every source and included 16 worker rows. One detailed run reported deadlines for backlog, workers and rates; the other three completed every source and published rates for 16 origins. Across the eight runs the lag phase was 2.445 s median, with canonical planning at 1.069 s and the native tail at 1.514 s. Worker readiness remained at 3.479 s median, while signed fleet cache and key probes were about 3.001 s. Earlier paired public measurements recorded 4.217–5.313 s in the combined lag path. Those runs occurred at different host load and do not isolate the effect of this change. A one-second full report and a fully native fleet status command remain open.

The frozen optimized proof binary was `fleet-tail-release/repo` with SHA-256 `074ccd77572335d79f631b6bd3e5b18853f7e996d7612274fd3bba02798f8a26`.
