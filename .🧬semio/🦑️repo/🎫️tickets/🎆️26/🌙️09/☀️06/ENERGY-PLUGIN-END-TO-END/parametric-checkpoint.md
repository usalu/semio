# Bounded parametric queue checkpoint: neutral feasibility

Status: detached feasibility proof only. No Rust journal, driver, queue, UI, or test owner was changed. The journal and its tests are claimed by another worker. This is not a native execution, event-history implementation, production decoder, or proof that the current text journal is equivalent.

## Existing authority

`🎛️simulation-plan/🚦️run-queue/🦀️.rs` is the event fold and owns private `plan`, `runs`, `computed_on`, `base_revision`, `queue`, `round`, `attempts`, and `end`. The current 8192-byte journal appends variable text; repeated continued, requested, resumed, bound, and ended events can consume it. Old completed outcomes must retain their individual revision when a superseded queue continues. A live ticket includes queue, round and entry, so losing round or run ID can bind or retire the wrong job. The existing journal serializes 13 values but currently drops `Comparable.basis`; a semantically complete representation must preserve its optional bounded currency and eight optional rates.

The current decoder accepts discard records anywhere; `x~0` appended after a valid queue resets the folded queue. Legitimate `append` clears the journal before `Discarded`, so a valid discard is a standalone header. `plan_of` also does not enforce the run/axis maxima applied by append. Both require coordinated replay-admission fixes; a bounded checkpoint must not import malformed state through either route.

## Candidate wire and proof

A versioned fixed-width cache of the whole folded queue has a fixed upper bound independent of continuation count or floating-point decimal spelling. The neutral fixture uses 0–16 entries and 0–3 settings; the maximal envelope always reserves all 16 slots:

- Header: magic 4, version 1, entry count 1, queue 8, round 4, attempts 4, end 1, base revision 32 = 55 bytes.
- Slot: setting count 1; three settings each parameter ID 1, target-presence 1, target u32 4, f64 bits 8 = 43 bytes. Status tag 1; computed-on revision 32; payload 187.
- A running payload requires run u64, completed u64, total presence and total u64 (25 bytes). A done payload reserves 13 exact f64 bit patterns (104) plus basis present 1, currency length 1, currency bytes 16, rate-presence mask 1, eight exact f64 bit patterns 64 = 187. Other status payloads fit.
- Total `55 + 16 × 263 = 4263` bytes; canonical padded base64 is 5684 ASCII bytes, or 5687 with the `p1~` discriminator, leaving 2505 bytes under the journal ceiling. Settings and float values use raw IEEE-754 bits, preserving signed zero and avoiding unbounded decimal forms. u32/u64 wire bytes are big-endian in the neutral proof. Parameter IDs need an explicit stable table.

`parametric-checkpoint.schema.json`, `parametric-checkpoint.fixture.json`, and `parametric-checkpoint.test.ts` are the language-neutral model and executable reference. Run 20270101T104741530Z-24627-wt1flc: 3 tests, 24 assertions. AJV validates the fixture, independent SQLite checks binary length, wire length, header and selected revision/status/outcome bytes; the separate JS codec round-trips maximum counts, 16 full outcomes and bases, signed zero, finite extremes, a live running tag, a stale computed-on revision, a requested entry, maximal queue/round/attempt counters and an empty discarded queue. Truncated and over-count headers are rejected. The schema and reference deliberately do not yet implement all hostile-input and queue-reachability validation; they are not production parsers.

## Required coordinated implementation

1. Add a schema-owned checkpoint value and a queue-owner export/import API with finite validation before creating any queue. It must include all private fields above, preserve every completed basis and computed-on revision, reject unknown tags, excess entries/settings, bad length, noncanonical booleans/padding, invalid UTF-8 currency and invalid basis, and validate safe state invariants without excluding reachable resumed/superseded states. Discard must preserve the last queue ID.
2. Check `round.checked_add(1)` on continuation before emitting/publishing any event. At u32 exhaustion, return a typed refusal and keep queue, journal and effect unchanged; never wrap into an old job tag. Keep the existing checked queue-ID exhaustion refusal.
3. Preserve event-sourcing: make the bounded checkpoint an explicitly derived, replaceable view/cache at a defined event revision. Keep the authoritative event stream in its actual event owner and publish event plus checkpoint atomically, or first establish a bounded canonical event authority with equivalent audit semantics. Replacing the sole authoritative history with a state snapshot is not sufficient by itself. Determine whether this window journal is only ephemeral materialization before adopting this representation.
4. Reserve the complete 5687-byte candidate and associated encode/decode allocations under existing paid ownership before dispatching or publishing. Verify the actual window-config and transport string limits, retain cancellation/retirement of abandoned buffers, and perform queue transition, event authority commit and effect publication as one transaction. Refusal must retain the previous exact state and publish no start, abort or dismissal.
5. Native laws must compare actual Rust event folds and restored queues after each generated event sequence, including repeated continue/bind/resume, stale revisions and basis, cancellation, terminal sweeping, progress, discard/restart, max counters, malformed/trailing data and full admission. Run the exact owned packages within normal capacity; tree-sitter or the neutral reference does not establish native equivalence.

The proposed fixed size proves only the envelope for the described fields. It is not a reservation for an unbounded authoritative event stream, nor evidence that a partial UI integration is safe.
