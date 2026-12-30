# Picked files up to 8 MiB: decision (2026-12-25)

**Decision: A, the staged original-media route, with a retained label.** Nothing is compiled or run.

## Why, by reading the code

| | A: original media | B: import chunks + reference |
| --- | --- | --- |
| Retained ownership | Exists end to end: `PagedBytes<8 MiB>` in `ControlledRetirement`, released page by page | `ImportStaging` is `Vec<String>`; needs a new paged owner, a token table and a resolve path into the job |
| Guest memory, 8 MiB | pages + one copy + pieces | 11 MiB of base64 text + bytes + pieces |
| Transfer | 2,048 pages of 4 KiB, at least 2 turns each (about 4,100 turns) | 342 chunk commands of 8 wire pages each (more turns; estimate) |
| Cancel mid-way | exists (`Control::Cancel`) | new |
| Framework change | name, media type and a 256-byte note carried beside the 8 words; 2 publication rules; 1 host line | staging, dispatch, job context |
| Other apps | only the PDF editors use the raw picker | every file import passes through the changed staging |

No C was found that is smaller.

## What the shared patch changes and why

1. **Label** (`📥️original-media`): `Control::Begin` already carried name and media type and the guest dropped them. They and the picker's note now travel inline (`OriginalMediaText<N>`, fixed arrays, nothing to release) to `OriginalMediaFormatInput.label`. `target()` lets an app choose the job by purpose.
2. **A picker may publish ordinary mutations** when the store keeps no original message (`typed-operation-unit`). Before, any non-paged mutation was refused.
3. **A picker without a document edit succeeds** (comparison). Before, its receipt ended `Refused` and the shell told "import failed".
4. **Host:** a picker that accepts any file (`*/*`) is never offered picture reduction (an attached PNG must stay byte exact).

## Why the old route ran for minutes

No super-linear algorithm was found. It is a **stall**, not work.

- A `String` is retired as one backing: `🌱️value/♻️retirement/🦀️.rs:341` quotes `release_bytes = capacity`; `:353` answers `BudgetExhausted` when the grant does not admit it, every turn, for ever.
- One phase of a turn may release `turn_release_share` = 524,288 B (`🏇️mounted-owner/🦀️.rs:72`, half of 1 MiB).
- The reassembled data URL is one `String` (`🎠️kernel/🎞️media-jobs/🦀️.rs:793`, then copied into the command). The size check is in the encode step (`🎮️command/🧬️op-binary/🦀️.rs:57`), whose refusal can only end the turn after the owners are retired.
- Fits the measurements: 64 to 256 KiB (URL below 524,288) die in 3 s; the 589,900 B font (URL 786,558) and 1 MiB (URL 1.4 M) never end.

Inferred, not traced: that this `String` is the stuck owner. The 5 ms of work per turn is not explained.

The new route never holds the file in one retired backing: the input is paged, the copy and the running job are plain owners dropped without a quote, and every operation holds at most 110,000 bytes.

## Limits

| Picker | Declared and real | Note |
| --- | --- | --- |
| attachment | 8 MiB | `set-embedded-file` through `in_pieces` |
| font | 4 MiB | through `in_pieces` |
| merge, replace page, compare | 8 MiB | 16 MiB needs a larger `RAW_MEDIA_BYTES`, a shared ceiling of host and guest |
| picture | 7,680 KiB | unchanged |
| signing key | 256 KiB | unchanged: the signing module is mounted by no module |

The host refuses a larger file before reading it (`import-size-limit`, English and German exist); the guest refuses it again at `Begin`.

## Patches and order

live, `wave4.patch`, Note's shared set (it already holds `shared-media-publication-without-original-message.patch`), `WAVE-5/integrated/wave5.patch`, then `raw-route-shared.patch` (9 files) and `raw-media-route.patch` (17 files). Both are needed together.

## Proved, inferred, not checked

- Proved: both patches apply without fuzz on a copy built in that order; the changed Rust files parse (edition 2021), the TypeScript file strips, the JSON loads.
- Inferred: that it compiles.
- Not checked: any type check, test or browser run. **The time for 8 MiB** (under 5 s needs about 1 ms per turn round trip; unmeasured). The paged PDF decoder inside a reserved job. A merge whose operation list itself exceeds 524,288 B of backing (the same shape as today's merge action). Subset editors (A, E, H, UA, VT, X) with the new host tools and work contract.
- Unchanged: the typed actions that take a data URL (`attachment` add, `embed-font`, `merge-document`, `replace-page`, `compare-document`) stay for commands and agents and keep the command limit.
