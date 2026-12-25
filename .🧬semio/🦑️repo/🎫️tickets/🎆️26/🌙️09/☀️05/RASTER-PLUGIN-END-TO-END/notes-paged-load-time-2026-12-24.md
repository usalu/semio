# ⏱️ Turns and time of a paged load in the browser (by reading, 2026-12-24)

**Host pacing.** A status poll every 32 ms (`nextArchivePollTurnV1`). While a turn answers `more-work`, the continuation drain submits the next one without delay, one per macrotask. So turns run back to back; the 32 ms is only the floor if the drain is not running.

**Guest per turn.** One ladder pass handles about 2–4 KiB (record receiving batches 4,096 work; a byte costs about two) and takes 2 items. A turn makes at least 32 passes (64 assured items), more inside its 8 ms slice, and at most 256 (the 1 MiB copy loan at a 4 KiB quote). So 64 KiB–1 MiB per turn.

**Passes for 1 MiB:** parent hash, record receiving, byte-vector copy, retirement of the pages, image hash: about 1,100–1,500.

| Document | Turns | at ~10 ms a turn | polls only (32 ms) |
|---|---|---|---|
| 1 MiB | 5–45 | 0.05–0.5 s | ≤ 1.5 s |
| 5 MiB | 25–230 | 0.25–2.3 s | ≤ 7 s |
| 50 MiB | 230–2,300 | 2–23 s | ≤ 75 s |

The wall time of one pass in wasm is **not measured**; every figure rests on it.

**If it must be faster.** (1) `RECORD_BATCH_BYTES`/`RECORD_BATCH_WORK` (native snapshot receiving) and the parent's hash chunk from 4 KiB to 64 KiB: the turn is then bounded by the 1 MiB copy loan, about 1 MiB per turn and phase, at least four times the assured rate. (2) The real cost is one action per byte in pack receiving: copying a page per action would cut the passes by more than a factor of ten; that is a change in the pack parser cursor, not two constants. Neither is needed for 1 MiB.

**Law** (`paged-reopen-crate-on-l2.patch`, not compiled): crate `…-editor-reopen-tests`, test `a_painted_document_above_the_paged_threshold_reopens_with_the_same_picture`: command door, 1, 5 and 50 MiB, paint–save–close–reopen on the 1 MiB one, prints turns and time. Native debug time is not browser time.

## First acceleration, in l2 (`paged-batches-64k.patch`, not compiled)
Record batch (bytes and Work) and the parent's hash chunk: 4 KiB → 64 KiB. Every quote is `min(copy grant, 64 KiB)` and every Work claim `min(fuel − invocation cost, 64 KiB)`, so a small grant takes a smaller batch instead of waiting (the fuel subtraction is new: without it a turn with less than 64 KiB of fuel could never step). The hash reads in 4 KiB pieces, no larger stack buffer.
**What it speeds up:** record receiving and the parent hash. The byte-vector copy and page retirement still move one 4 KiB page a pass, so expect about a factor of two, not sixteen.
**Cost:** the 32 assured passes of a turn can now use the whole 1 MiB copy loan before the 8 ms slice is looked at, so a single turn can take longer (worker thread, not the interface; duration not measured).
`plugin-document-media` is at 262,070 of 262,144 bytes (docstrings trimmed to fit).
Backlog, after the release: copy a page per action in pack receiving (more than ten times faster).
