# Copy stock after decoding: static reading (2026-12-23)

The cause of the stall was found later and is none of the candidates below: see `SMALL-TURN-FUEL-STALL-2026-12-23.md`.

E = `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🚪️io/💾️binary/📸️export/🦀️.rs`, C = `🧰️framework/🔨️modules/🎒️pack/🌱️value/🛫️encode/🫳️borrowed/🎒️document/⏳️cursor/🦀️.rs`, J = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📥️natural-file/🦀️.rs`.

## Result
No step was found that restarts from the beginning. The cursor keeps phase, staged range, raw offset, compressed byte and segment across actions; the measure pass compresses once and the emit pass copies the kept blocks. The "recopy each turn" hypothesis is **not supported by the code**, and no cause of the fuel-512 stall is proven.

## What the code does with copy bytes
- `copied_bytes` is a quoted currency, not measured memory traffic.
- E `work()` / `advance`: every action adds `HEADER` (64) on top of its events; the final-page donation adds `2 * count + HEADER`.
- C `fixed()`: an emitted byte is one event quoting 1 or 2.
- J `advance_pack_export`: up to 4,096 actions per turn inside `with_original_work_loan(fuel, …)`; it stops as soon as `retained_progress` is unchanged.

## Candidates for the stall, unproven
1. E `advance`: `Ok(PagedListReservationOutcome::Denied) => return Ok(Default::default())` costs fuel and records nothing, so a permanently denied reservation repeats forever. The reservation's work quote is about 108 natively, below the failing fuels 256 and 512, which argues against it.
2. C `segment_run` / `advance_batch`: an action that sets `last_work = 0` returns without progress. No path was found where this persists.
3. A step outside the export (adopt genesis, publish, or the host's per-turn overhead). The failing run spent about 4.3 KB of copy stock per host turn over 118,673 turns.

## Fix to try once measured
If the trace shows a denied or zero-progress action repeating: have the action report the unmet demand so J yields with it or refuses with a typed error, instead of returning success without progress.

## Measurement
`the_copied_bytes_of_a_thesis_open_are_measured_per_phase` (import `component::controlled`, `SEMIO_PDF_COPY_MEASURE=1`) prints decode/lift/publish phases and Pack export. It omits SPR export, adopt genesis and host overhead.
