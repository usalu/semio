# 📏️ Large PDFs: state on 2026-12-24

Nothing is fixed. No native measurement has run yet (the compile queue never reached it).

## 36.5 MB image PDF: `WorkLimit: retained clone byte progress overflow`

Proved by reading:
- The text is produced only by `RetainedCloneProgress::checked_add` (`🧰️framework/🔨️modules/🌱️value/🎟️control/🧬️contract/📏️physical/🦀️.rs:57`); `usize` is 32 bit in the wasm guest.
- It surfaced in a job step (`T/🗑️generated/t-large/console-timing-images-en-US.log`: `[actor] original-turn.semantic`).
- The fixture has 30 DCT images (36.3 MB) and 961 small Flate streams.

Not found: which accumulator passes 4 GiB.
- Unlikely (read): PDF decoder (2 copy bytes per body byte, 128 per token), per-crossing job spend, per-tenure actor stock (2^31, reset at succession).
- Suspects (inferred): quoted copy currency of the Pack export (`store/🚪️io/💾️binary/📸️export/🦀️.rs:72`); actor-lifetime `reserved_spent`, not reset at succession although `reserved_work` is (`actor/🎟️retained-turn/🎟️context/🦀️.rs:96`), which only collects small return copies.

## 437 MB for the 0.8 MB, 120-page PDF

Proved from the fixture: 3963 objects, 3720 Flate streams, 442 KB decoded, about 55,000 tokens. Above the 81 MB baseline that is about 90 KB per object.

Read, not measured:
- Flate keeps nothing per stream: one decoder at a time, window released on close, encoded body retired (`🚪️io/📥️import/📖️interpreted-streams/🦀️.rs:141-241`).
- Decoded bodies hold at most one 4 KiB page per small stream, about 15 MB per copy.
- Page operations are held twice (`page.content` and the admitted page role), one role per page. Small here.
- Cause unexplained.

## Measurement, ready to run

`requeue-measurement.sh` waits until the gate holder's name contains `pdf-slim`, then queues at priority 3. It builds `~/.l/3f08/lg/c` (copy-on-write clone of `~/.l/3f08/w3/c`, manifest paths rewritten to the copy).

The test `an_open_reports_accumulators_and_heap` (natural-route crate) opens small, long and images as the browser does and prints into `T/🗑️generated/cargo/lg-open.log`:
- `ACCUMULATOR <file:line> copy <total>` each time a `checked_add` total crosses a 64 MiB step (native is 64 bit, so watch `past_u32`),
- `STAGE` and `PHASE` changes, live heap over time, heap after open, what a snapshot clone holds,
- for files under 4 MiB, `malloc_history` by size and at the high water mark into `T/🗑️generated/lg/`.

It has never compiled.

## Patches

Both are diagnostics against the integrated stack. Do not land them.
- `measure-framework-DO-NOT-LAND.patch`: `🧰️framework/🔨️modules/🌱️value/🎟️control/🧬️contract/📏️physical/🦀️.rs`, `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📥️natural-file/🦀️.rs`
- `measure-pdf-DO-NOT-LAND.patch`: `B/🚪️io/📥️import/🔁️controlled/🦀️.rs`, `B/✏️editor/🧪️tests/🔬️unit/📄️natural-route/🦀️.rs`

## Compile lane

A lane belongs to a workspace directory plus a crate set (`unit-cache/🧵️lane/🟦️.ts:44`). The copy has its own directory, so it cannot overwrite a live lane's record. It takes a new lane or the least recently used free one, and the pool trims idle lanes, so warm units of others are not guaranteed safe.
