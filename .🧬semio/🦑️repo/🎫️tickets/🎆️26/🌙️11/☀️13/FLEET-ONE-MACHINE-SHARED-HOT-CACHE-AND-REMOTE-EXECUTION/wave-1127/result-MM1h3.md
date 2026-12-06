ready to land: MM1h3 (8 files, /Users/ueli/semio-wave-sp/1204/MM1h3/stage) queued after MM1h2b,A1Rc,MM1b4, precheck OK for it

# MM1h3 result

## What changed
- Wait facts natively: new Rust twin `🌡️host-capacity/🧭️wait-facts/🦀️.rs` (changed dimensions, bounded exit incl. `wait-limit`, facts, words, `host_line`) driven by the same schema `🧭️wait-facts/🧬️schema/🔣️.json` that the TypeScript twin uses (MM1b): no duplicated strings. `backfill` `show`/`tell` made `pub(crate)` and reused. The native status prints `[capacity]   <facts line>` for every request the decision leaves waiting, before the queue lines, exactly where the TypeScript command prints them (HR2b2 chain version).
- Earliest-start difference (600 s vs 599 s): cause is the report clock, not rounding (both sides round half up). The native reader decided admission at instant `at`, then ran the helper census (`ps`/`lsof`) and read a fresh clock for the text, so seconds that count from a forecast end printed against a later instant (a run of 0.3-0.4 s here under load, more when loaded) while the forecast finish noted at `at` printed against the earlier one: one report told at two instants. Fix: `Observation` carries `at` and `try_run` tells every line (model and text) at that instant.
- Test: MM1h2's native-vs-TS test now compares the text in en and de for both scenarios (report scenario and queue/foreign-liveness scenario). Because the native process has its own clock, the oracle (TypeScript reader) renders at every 100 ms clock inside the window the native run happened in and the native text must equal one of them (a single clock for all lines); JSON stays compared at the exact instant. The queue scenario now also asserts the wait-facts line and the earliest-start line appear.

## Proof (chain overlay of MM1h2b+HR2b3b closure with MM1h3 on top, private target, pinned nightly, nice 15)
- Native `repo` builds; status test 5/5 pass three times (71 expects), en+de text equal the TypeScript reader.
- Rust twin tests 6/6 in-tree (`cargo test -p semio-framework-repo-cli --lib wait_facts`) and in a standalone scratch crate: 120 shared vectors (independent Python model of the MM1b oracle, all 5 exit kinds, 3 causes, 11 dimensions), the 2 incident texts of the TypeScript twin in en/de, head bound/estimate/starved/offload lines. Mutation ceil->floor in the seconds is caught.
- Stage-restricted tsc of the changed test file: no error in it (remaining errors are chain-only, in other stages).
- Not provable deterministically: the 600/599 flip itself (it depends on process timing); the single-instant property is what the per-window test checks, a two-instant native report fails it whenever census time crosses a half second.

## Overlay faults (proof overlay only, not in the stage)
- Layering the approximate chain leaves conflicts in operations catalog/schema/requires (N3d vs JH1b: hand-merged), `native-build/admission` still imports `hostFloorMegabytesV1` from the decision facade HR2b4b removes (pointed at the host leaf), and the mcp build surface lacks the `fleet replica` exclusion (FX2a's fix). A parallel second boot of the overlay left `✏️s` half cloned; re-cloned.
- Overlay, dead clone and target dirs deleted.

## Files
Tree (new: 3): wait-facts rs, tests rs, vectors fixture (`🧪️tests/🧫️fixtures/🎯️vectors/🔣️.json`). Changed: gate status rs (module + `Observation.at`), backfill rs (2 visibilities), command rs (clock, policy), status rs (wait lines), status test ts.
Generator of the vectors: /Users/ueli/semio-wave-sp/1204/MM1h3/genvec.py.
