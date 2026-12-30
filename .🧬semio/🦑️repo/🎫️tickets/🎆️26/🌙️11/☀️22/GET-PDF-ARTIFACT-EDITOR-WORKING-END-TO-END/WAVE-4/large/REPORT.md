# 📏️ Large PDFs, 2026-12-25

## Patches

| Patch | File (framework crate, tell other sessions) | State |
| --- | --- | --- |
| `1-job-lifetime-total-saturates.patch` | `🧰️framework/🔨️modules/🧵️job/👷️worker/🎟️authority/🦀️.rs` | approved by Note; not compiled, not tested |
| `2-overflow-names-its-site-DIAGNOSTIC.patch` | `🧰️framework/🔨️modules/🌱️value/🎟️control/🧬️contract/📏️physical/🦀️.rs` | for one browser run only; do not keep; not compiled |

Both pass `git apply --check` on the live tree together.

## 1. `retained clone byte progress overflow`

All counters below are `usize`: 32 bit in the guest, so each overflows only above 4 GiB (4,294,967,295). There is no smaller limit. The `402 MB` and `566 MB` in the native log are values when the run stopped; the steps in the log are my 64 MiB print steps.

| Counter | Owner and reset (read) | Can it pass 4 GiB? |
| --- | --- | --- |
| A: job total, `authority/🦀️.rs:271-272` | the job's authority; never reset | yes, the only one that grows without bound |
| B: step ledger, `ledger/🦀️.rs:213` | `OriginalActorContext::fresh_spent`: `borrow_context_for_turn(.., &mut self.fresh_spent)` in `actor/🎟️retained-turn/🎟️context/🦀️.rs:106`; reset at each succession (`:96`), so it lasts one tenure | no: `StepLedger::assemble` asserts it fits the tenure grant (`ledger/🦀️.rs:106`) and `post_retained` refuses a receipt above it; the tenure stocks I found are at most 2^31 (which one the plugin guest gets is inferred) |
| C: reserved observer, `ledger/🦀️.rs:364,368` | `OriginalActorContext::reserved_spent`; never reset | only small return copies; not plausible |
| the export's local `spent` | bound as the physical recipient, new per crossing | no |
| return ledger | reset at succession | no; it also has its own error text |

My earlier statement that the step ledger's recipient is new per crossing was wrong: that is the physical recipient. B must not be capped, since grants are computed from differences of it; no patch changes it.

A's getter (`:230`) is read by `OriginalWorkerAuthority::retained_progress` (`:164`) and `outcome-and-rejection/🦀️.rs:22`. I found no production caller of either and no difference formed from A, so saturating changes no computation. Per-step grant checks stay.

Is 4 GiB within 183 s plausible? It needs 23 MB/s. Native debug under tracing did about 2.1 MB/s, so an optimised guest could. But it is 117 times the file, more than legitimate work explains. Two possibilities remain, both inferred: A counts a decode that charges far too much or repeats (then patch 1 turns the refusal into a very long or endless open), or one operand is already saturated (error paths use `saturating_add`), which fails on the next addition at any total.

Patch 2 decides: the message becomes `... overflow at <file>:<line>: <total> + <step>`. An operand near 4294967295 means a saturated value. With patch 1 applied too, the run shows one of: the file opens; the message names another site; no message and no end, so A was the counter and the amplification is the real fault. Without patch 1 the site `authority/🦀️.rs` confirms A directly. While patch 2 is applied, the law at `🧵️job/⏱️context/🧪️tests/📊️native-progress/retained-charge.rs:195` fails on the text.

## 2. Why 36 MB are copied so often: open

Natively 528 MB of copy were charged (the test fixture's whole stock) with the lift of `images.pdf` unfinished, over 14 times the source. The preparation is cheap; the growth is in the lift phase. By reading, the DCT hash charges 2 bytes per byte, about 73 MB for all images, so something else repeats or charges more. I could not find it by reading. It needs one instrumented run: copy and calls per lift stage (only with your word).

## 3. Digest and peak

- Digest: linear. One SHA-256 per object, streams read in 4 KiB pieces (`🚪️io/📥️import/🗃️original-custody/🦀️.rs:255-296`). The `15702 ms` line is not its duration: `HEAP` lines print only when the heap grows by 8 MB, and `PHASE` lines carry no time. Its cost was not measured.
- `long.pdf` natively: live heap 37 MB after open, sampled peak under 50 MB, snapshot clone 7.7 MB. The open itself does not reach 397 MB.
- Inferred: the browser's peak comes after the decoder, in the windows (the warning follows the first render), plus wasm memory that is never returned. The native test renders no window.
- Allocation sites after open (`long-allBySize.txt`, stack logging on): one 4 KiB page per decoded stream, 3720 of them, 20.7 MB with their headers (about 15 MB of pages); page operations held four times (lift, page program, snapshot page clone, diff schema), 2.7 MB each. Real, but not the peak.

## Page edit in the long file

Proved in the browser: the edit paints in 1.1 to 2.5 s. It waited behind queued page turns, about 270 ms each. `sweep-timings.ts` passed the page check on any page with the same marker colour; it now also reads the page number (not rerun). The speed lane has the queue, the disappearing canvas and the thumbnail limit.

## Left behind

- `../../WAVE-3/large/measure-*-DO-NOT-LAND.patch`: the instrumentation and the open test.
