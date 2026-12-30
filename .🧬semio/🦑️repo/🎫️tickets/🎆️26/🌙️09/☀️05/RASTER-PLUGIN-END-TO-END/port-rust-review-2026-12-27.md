# Review of the Raster Rust port, 2026-12-27

Result: `port-rust-2026-12-27.r2.patch` (same 29 files, beside this file). `patch --dry-run -p1` is clean on live. The 24 `.rs` files parse with `rustfmt`, the 5 JSON files parse. Nothing was compiled or run; live source was not edited.

`P` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`, `X` = `🧰️framework/🔨️modules/🔲️pixels`, `E` = `✏️s/🔌️plugins/🖨️raster/…/✳️any/✏️editor`. Line numbers are those of the patched copies in `~/raster-port-rust/new`.

## Fixed in r2

| # | Where | Failing scenario | Fix |
|---|---|---|---|
| 1 | `P/…/📬️typed-operation-unit:168` | **Lost edit.** "Edits nothing" ignored effects, tasks, events, extension invocations and drafts. A command emitting only `Effect::LoadDocument` (the set-active-example and document-load helpers of many plugins), overlapped by an edit, was rebased and published: the document built from the old root replaces the edit. Before the patch it was refused `interactive-job.stale`. | Rebase only with no draft, extension, event or task, and only host-UI effects (notify, tool, utility, window, dispatch, replay). New fixture case and test: a `LoadDocument` over an intervening edit is refused. |
| 2 | same, `:169` | Hardening, not a reachable defect: child and group vectors are moved into `pending_child_publication` / `owned_child_group`, after which the emission looks edit-free. The pump routes those to other units today. | Both must be absent. |
| 3 | `X/📸️jpeg/📥️decode/🦀️.rs:102,112` | `jpeg_turn_stops_when_its_time_is_over` fails: when the first action is a single step (birth, markers), the "free first ask" is spent on the second action, so a turn performs two. | The free pass ends with the first performed action (`Cell`). |
| 4 | `X/📸️jpeg/📥️decode/🧪️tests:93` | `jpeg_turns_stay_few…` fails: one capacity allocation ends a turn, and birth plus allocate make 16 of them, above the bound of 4. | Only turns that allocate nothing are counted; bounds kept. |
| 5 | `X/📷️png/📥️decode/🧪️tests:284` | `png_turns_stay_few…` fails the same way (palette, alpha, range, output, current, previous, history; bound 4). | Same counting. Bounds widened to 32 / 64 / 512, because the copy quote per row may reach about 2 × 3.4 KiB (inflater size, estimated). The old decoder needs thousands of turns. |
| 6 | `X/📷️png/📥️decode/🏃️batch:118` | One inflate action runs with `continue_work` ignored and is bounded only by output and work. A file of many empty DEFLATE blocks consumes the whole source fragment in one action (up to 2^24 work, no deadline check). | The fragment of one action is capped at `RUN` (32 KiB). |

## Open, not fixed

1. **D2 is only partly fixed.** `📬️typed-operation-unit:169`: while a config publication is pending, an intervening edit still refuses it `interactive-job.stale`. Only the worker and capture window is covered.
2. **A config value computed from the old root now publishes.** Example: a magic-wand selection computed before a paint stroke lands is stored unchanged. A changed extent is refused later (`raster.selection.extent-changed`); changed colours are not. This holds for every plugin whose config is derived from the document.
3. **Decoder grants bound less than before.** `X/📷️png/📥️decode/🏃️batch:124`, `X/📸️jpeg/📥️decode/🏃️batch`: one item moves up to 32 Ki units and reports a few dozen to 256 copied bytes. Callers that pass no deadline (`X/🖼️image/📥️decode/📄️paged.rs:43`, the `jpeg` phase of `🖼️image/📥️decode`) are now bounded by their work grant alone.
4. **GIF, BMP, TIFF, WebP** (`E/🎞️reserved-import/🪜️base64`): no deadline, up to 256 items with a 2^24 work budget.
5. `E/🎮️commands/🎚️set-filter-parameter`: the German notice prints a decimal point (`0.01`), not a comma.

## Checked, no defect found by reading

- Checkpoint: `document_pair` is `print_document_pair_sealed(.., None)`, the same pair `document_pack` returns; `PluginApp` has one implementor.
- PNG conversion (16-bit, palette, tRNS, Adam7) and JPEG conversion (progressive, CMYK) use the unchanged functions. Run bounds and work subtraction cannot underflow or overflow.
- Flatten and merge: only the work per step changed, so mutations and undo are the same. Cancellation is still checked between steps; one composite action is at most 16,384 units.
- `raster.filter.unchanged` reaches its notice through the carrier codes (`app.message`, `value.refusal`). Crate paths and visibility of the new functions resolve.
- The existing laws `documentEditEphemeralCases`, the source anchors of the publisher and the PNG batch-yield law still hold by reading.

## Hold back

- **Nothing outright.** Highest risk is D2 (`📬️typed-operation-unit`, its test, fixture, test host, part-7): shared by every plugin. It is separable; hold it if the plugin typed-command tests cannot run right after landing, or if open item 2 is not acceptable.
- S1 (decoders, import contract): land, but do not call it done before a timing and a cancel-during-import run.
- S3 and W2 share `E/🧵️retained-commands`, so they land together.

## Only a compile or a run can settle

- Every type and borrow check, above all the closure in `advance_while` and the new test helper generics.
- Whether the empty emission reaches `AwaitingAck` with a non-fault page in the new publication law, and closes cleanly with a pushed `LoadDocument`.
- The turn bounds of fixes 4 and 5; the PNG steady-copy, funding-interruption and paged laws under run batching.
- Raster import tests that expect to observe or cancel an intermediate decode: a decode now takes far fewer turns.
- Whether a 65,536-unit bake step stays within 7.5 ms, and what the framework does when it does not.
- Whether 4 MP flatten and merge now succeed (the port report says the same).
