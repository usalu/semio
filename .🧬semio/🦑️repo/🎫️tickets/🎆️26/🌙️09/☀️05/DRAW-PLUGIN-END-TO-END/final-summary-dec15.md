# Draw Plugin End to End: Final Summary (Dec 14 to 15)

## Result

The draw plugin works end to end in the browser, in both English and German. The full run below was on the component built in pipeline `k14` (wasm sha `11989688…`), and every journey passed.

| Journey | en | de |
|---|---|---|
| browser-acceptance (13 steps: boot, blank, example, copy, paste, cut, attach, rectangle, undo, redo, persisted, export, reload) | 13/13, no errors | 13/13, no errors |
| tools-keyboard (27 steps) | 27/27 | 27/27 |
| layers-arrange | exit 0 | exit 0 |
| io-viewer | exit 0 | exit 0 |
| attestation, viewer, blank-switch matrix | exit 0 | — |

- After reload, the restored document exports a PDF with the same pixel digest as the edited document (`4e6010…`).
- Undo takes about 240–290 ms and redo about 330–365 ms.

The confirmation run on the build that includes the Dec 15 store and retained-clone fixes, pipeline `k16`, is recorded at the end of this file.

## Draw and Product Fixes

- **Double paste.** The app keybinding and the command palette both handled Mod+v. ShellHost now has a keyboard claim protocol (`claimKeyboardEvent` and `keyboardEventClaimed`), with a corpus test `⌨️keyboard-claim`.
- **Pen Escape.** The document-level Escape handler for window panes ran before the app could cancel a pen draft. It now gives Escape to the app through an interaction rank (`ESCAPE_RANK_INTERACTION_V1`) and `appOwnsEscapeV1`, with corpus cases.
- **Delete, undo and redo refused during long gestures.** The snapshot-read slot table (1024 slots) filled up during a hot marquee drag because the config and draft publication lanes never drained returned reads. The fix:
  - `needs_pump` plus inline pumping and headroom waits;
  - a regression test, `a_hot_interactive_loop_beyond_the_table_drains_inline_and_never_stalls`.
- **Keyboard access to the canvas.** The drawing canvas could not take keyboard focus. `WasmCanvas` now gets `role=application`, `tabIndex=0`, an aria-label in en and de ("Drawing canvas" / "Zeichenfläche") and a focus ring, with a corpus test and a React DOM test.
- **Simplify undo.** The product was correct; the journey compared canvas pixels. The journey now compares path geometry.
- **Earlier draw fixes (Dec 14):**
  - `DrawingImageAsset` schema;
  - SVG `xlink:href`;
  - resumable and cancellable SVG path cursor (TS and Rust twins);
  - turn-capacity admission in the SVG deserializer;
  - inspector simplify control;
  - clipboard regression test.

## Framework Fixes Found Along the Way

### Store and Value Engine

- **Retained clone: quadratic cost.** The box, option and record cursors re-walked the subtree below them on every turn. They now use a single-pass `advance_selection`. `Forward::is_recorded` is now O(1).
- **Retained clone: close never finished.** A close could quote more depth than the grant allowed, so cancelled partial copies never finished closing. Fixed in `📋️field`; the full cancel sweep is restored.
- **Snapshot-read leases.** A cold return left the slot marked as terminal, so it was never released.

### Build and Cache Tooling

- **Unit-cache temp-dir race.** Two compiles of the same crate ran at once and shared one rustc temporary directory, which produced a corrupt rlib and an undefined symbol at link time. Each unit now gets its own temp directory. There is a test with a Python oracle.
- **Unit-cache uploader hot loop.** For 25 hours the uploader rewrote about 3,900 queue files every minute while uploads were denied. That flooded `fseventsd`, which grew to 6–8 GB. Changes:
  - The uploader now backs off per denial reason and writes nothing while denied.
  - The queue is capped at 1,024 entries, with time-based expiry.
- **Typecheck memory request.** The request was a fixed 4096 MB with no minimum, so it could wait forever. It is now sized per project and file count, with a 1536 MB minimum and a cap at the host ceiling. A request whose minimum cannot fit is now refused quickly, with an en and de message.
- **Snapshot false churn.** The batch copy path recorded an identity based on mtime only, while every other path uses max(mtime, ctime). As a result about 110,000 files looked like they were changing on every capture. The Rust tests pass. The real-tree measurement still waits for a rebuilt `repo` binary.
- **window-config tests.** A misplaced `commit_policy` test target lived in the wrong crate. It now belongs to job-clock (2/2 pass), and window-config passes 13/13.

### Earlier Infrastructure Fixes (Dec 14)

- lease transaction materialization
- `lightExempt` for `uv run`
- snapshot inventory: unreadable sources and ctime identity
- replica directory modes (`ensureDirectoryV1` and `repair_directory`)
- capacity gate: refuses requests it can never satisfy
- cache-gc: stage overlay retention
- repo CLI compile breaks
- `hostTotalBytes`

## Open Items Handed Over

1. **Fleet write retirement.** The fleet server retired this machine's origin `g1-m10` for writes on 2026-12-12, after a stale-base write. Lifting it is an administrator decision (`bun sw-retire.ts g1-m10 undo`), so it was left alone. Until then this machine cannot upload to the shared cache.
2. **`fseventsd` memory.** `fseventsd` still holds 7–8 GB, from the uploader churn. Only a restart as root frees it (`sudo killall fseventsd`). Until then this 16 GB machine can give each grant only about 1.8–2.5 GB.
3. **Retained-clone per-turn cost.** The per-turn cost is still proportional to nesting depth: one protocol frame per level is re-entered from the root. Making it O(1) needs a redesign of the clone-route protocol. The depth test now takes 19 s instead of 238 s.
4. **Path-envelope tests.** These tests were already failing before today's changes and still fail. The budget test also fails with `tracked-file-list-required`.
5. **Snapshot false churn: verification.** After the `repo` binary is rebuilt, run `batch-files.test.ts` with `SEMIO_NATIVE_COPY_TEST_REPO` set, and run a real-tree capture. The expected result is zero churn files.
6. **Wrong ticket closed.** A subagent's `ticket_close` without a `path` closed another ticket (`26/12/10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY`). It was reopened. `ticket_close` should refuse when no path is given.

## Speed-Up Recommendations

See `status-and-speedup-dec14.md`. Today's findings add:

- Watch `fseventsd` and the file-change rate of the tree as health signals.
- Every background daemon must back off when its work is refused.
- `repo typecheck` advertises "seconds" but took 38 minutes. Snapshot false churn and generated-input planning dominate that time.

## Confirmation on Build k16 (Dec 15)

Build k16 includes the Dec 15 store, retained-clone and snapshot-read fixes (wasm sha `bee5dc8f…`). It was served at `http://127.0.0.1:60598/`. Every journey passes in English and German.

| Journey | en | de |
|---|---|---|
| browser-acceptance (13 steps) | 13/13, no errors | 13/13, no errors |
| tools-keyboard | 27/27 | 27/27 |
| layers-arrange | 38/38 on 3 reruns | 38/38 on 2 reruns |
| io-viewer | exit 0 | exit 0 |
| attestation, viewer, blank-switch matrix | exit 0 | — |

The first English layers run failed once, at step 33: after a Backspace delete, undo did not bring the shape back. That run was under heavy memory pressure (load above 9, and the step took 29 s instead of about 5 s), and the failure did not come back in 5 reruns. Details are in `backspace-undo-k16-dec15.md`. If it happens again on an idle machine, run with `DRAW_ARRANGE_DELETE_TRACE=1`.

The script `journeys-30.sh` changed:
- `ONLY` selects a subset of journeys, and `MEM` sets the memory request.
- It also runs browser-acceptance.
- It writes a terminal status: either `done` or `failed:<journeys>`.

## Ticket Acceptance Criteria (Dec 15, 17:00)

| Criterion | Result | Details |
|---|---|---|
| Crate checks natively and its tests pass | `semio-hub-draw` and `semio-hub-draw-component`, successors of `semio-s-plugin-draw`: cargo check exits 0, tests 4/4 | `crate-descriptor-verification-dec15.md` |
| Builds for wasm32-wasip2 | the k16 component build succeeded (wasm `bee5dc8f`) | above |
| Owner descriptor pair is regenerated and the registry accepts it | regeneration is byte-identical and stable on a second run; `verify-draw-registry-26.ts` verifies 1/1 | `crate-descriptor-verification-dec15.md` |
| TS package tests pass | 25/25 files, 154 tests, 0 failures | `ts-and-dev-6064-verification-dec15.md` |
| `🛠️dev✏️draw⚛️react` boots on port 6064 with a working canvas, panels and actions | HTTP 200; browser-acceptance passes 13/13 in en and de with no errors | `ts-and-dev-6064-verification-dec15.md` |

## Fundamental Fixes Beyond Draw

- **Path-envelope tests.**
  - The diagnostics test parsed a refusal's message text instead of its structured value.
  - The budget test listed git-tracked files inside the source snapshot, which has no `.git`. It now reads the list from the live checkout.
  - Results: path-envelope 3/3; budget 4/6.
- **Two budget failures remain.** They are real violations of the 256-character path limit, and neither belongs to draw:
  - Three non-draw cargo packages have names that are 1–3 characters too long.
  - 58 source trees were copied into other tickets (BIM, generated record codecs, procedural 3D).
  - Fixing them is for those tickets' owners. See `path-envelope-tests-dec15.md`.
- **`fseventsd`.** It was restarted (by the user), which freed about 8.8 GB.
