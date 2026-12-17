# s3d-digest report

## Result
The hypothesis is refuted. The Store canonical edit digest already runs wide, so no digest change can save a turn. Turns before: translate 9, delete 9 (ceiling 8). Turns after: unchanged at 9 and 9. The law still fails and nothing in the lane's scope fixes it.

## Evidence
Probe in the `PreflightingCommit` digest block of the Store bundle (removed again). The law ran with it and printed one line per digest step:
- `window=16384` on every step, and the work quote was admitted every time, so there is no narrow fallback.
- `available_work_hint=Some(1000000)`, so the wide quote is never fuel-limited.
- Copied bytes per step range from 0 to about 6900. The digest takes about 22 steps per edit (312 digest steps across 24 preflight passes in the run).
- Those steps are fixed ceremony, not 256-byte windows: native admission and projection, source constructor, alias or tree construction, header, take-owner, source close, finalize, then close and release steps. The count scales with the number of distinct owners and phases, not with document bytes.

A seal-level run confirms the seal chains: a 20 KB document is Counted in about 3 turns (up to 32 KB copied per item) and then Hashed, with only the Header phase (one narrow turn per 256 header bytes, the header is the edit id plus a few fixed bytes, about 90 bytes in practice) staying narrow.

The seal's `chains()` is true in Count and Hash, and `advance_window` consumes the whole window.

## Where the turn is lost
The Store receiving run still costs about 134 one-item units over turns 18 to 23 (12, 1, 7, 54, 28 and 32 store units). The roughly 22 fixed digest steps per edit are a large share of that. Saving a turn would need fewer ceremony steps per digest, for example chaining admission, projection and construction in one effect, or merging the Header, TakeOwner, SourceClose and Finalize steps. That is a larger change to the seal and the digest wrapper, outside this lane.

## Changes kept
- `🧰️framework/🔨️modules/📡️replication/🎮️mutation/✏️edit/🧪️testing/🧬️retained-sources/🦀️.rs`: `replied` gains the `From<ValueError>` bound that `drive_reply` requires. Without it the edit crate's lib tests did not compile.
- `🧰️framework/🔨️modules/📡️replication/🚪️io/📝️text/🧵️canonical/🔏️seal/🧪️tests/🦀️.rs`: borrow fix in `a_wide_window_seal_chains_fill_and_hash_to_the_narrow_digest_in_fewer_turns` (it did not compile: `owner` borrowed mutably and immutably in one call).

## Pre-existing failing test, now visible
`a_wide_window_seal_chains_fill_and_hash_to_the_narrow_digest_in_fewer_turns` compiles now and fails. Its bool-array document costs about 18 work per element, so the window holds few elements: 469 chained vs 785 narrow turns, below the asserted 8x. Its `last_turn_work <= quote` assertion also fails at the narrow baseline (work 911 against a quote of 256), so the narrow quote under-prices element-heavy and long-string runs. This is a real quote gap in the canonical tree work accounting, worth its own ticket. The other 4 seal tests pass.

## Tried and reverted
A backoff over windows (halving from the grant window cut to `available_work_hint` down to 256) in the bundle digest block, with `work_window_within` and `narrower_work_window` in the seal and matching trait methods. The law showed no change (9 and 9), the wide quote is never refused, so all of it was reverted. No debug tracing remains.

## Not run
Store bundle tests were not run, as the bundle crate is back at its original content.
