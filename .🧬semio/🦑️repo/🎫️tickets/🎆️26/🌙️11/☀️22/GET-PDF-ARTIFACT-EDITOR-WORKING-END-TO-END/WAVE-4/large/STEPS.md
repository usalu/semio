# 🪜️ Steps on the route that opens a PDF file

Reading of the live tree and of `T/🗑️generated/lg/lg-open-numbers.log` (native debug, stack logging for small and long). Nothing compiled or run.

## Finding

The route does **not** repeat Note's pattern of one decoder step per pump. It does not use `advance_document_archive_load`. `drive_typed_operation_worker` pumps up to 256 times per host turn until the grant or a 4 ms wall is used (`🧵️instance/👷️jobs/📥️staging/🧾️typed-operations/🦀️.rs:52-95`, `👷️job/🦀️.rs:257-260`), and the decoder loops inside one job step.

What can end a turn early is the **64-item grant** of the preparation phase (`🏇️mounted-owner/🦀️.rs:58`). The decoder posts one item for each allocating call and stops at zero items. That `long.pdf` is item-bound is **inferred**: 969 turns x 64 = 62,000 items for 3,963 objects, about 16 each. The log records no item totals for a finished open.

## Numbers

**The log has no per-phase times or turns.** `PHASE` and `STAGE` lines carry no time or count. Transfer, digest, snapshot, genesis and first render are not separable; first render is not in the run at all. Whole-open figures:

| File | Bytes | Intake turns | Settle turns | Bytes per turn | Time per turn | Copy charged | per file byte | per turn |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| small | 19,811 | 129 | 64 | 310 | 42 ms of the whole 2.7 s | 7.6 MB | 386 | 119 KB |
| long | 794,139 | 129 | 969 | 820 | 51 ms | 176.5 MB | 222 | 182 KB |
| images, stopped | 36,538,650 | 129 | 55,182 | under 660 | about 5 ms | 528 MB | over 14 | 9.6 KB |

The 129 intake turns are the same for every size: the test hands the file over in memory, so browser transfer is not measured. Times are debug and traced; do not carry them to the browser.

## Step functions

| Phase | Takes per call | Bound | Loops within the slice |
| --- | --- | --- | --- |
| decode (preparation, lift) | up to 64 units, or 4,096 body bytes | 4,096 units, 3.75 ms, turn grant; an allocation demand it cannot meet ends the step | yes; a settlement after every allocating call |
| source custody, graph digest | 4,096 bytes | same loop | yes; both keep their offset |
| pack export | one codec action | up to 4,096 actions, half the step time | yes |
| adopt genesis, publish | one action | 2 to few steps | not needed |
| first render | not read for this report | | |

**Re-copying from the start: none found.** The source is read by offset, custody and digest keep their place, the export cursor keeps its phase, and the reference decoder reads the whole file once. The "14 times" is charged copy, a quoted unit (2 per body byte, 128 per token unit), not measured memory traffic. Why `images.pdf` is charged so much is still unexplained.

## Patches

Both pass `git apply --check` on the live tree; wave 4 and `WAVE-5/integrated` do not touch these files. None compiled or tested.

| Patch | Owner | Effect |
| --- | --- | --- |
| `3-pdf-decoder-settles-allocations-per-batch.patch` | PDF | **NOT in round two** (no claimed gain); allocations of one batch are settled once |
| `4-shared-preparation-items-FOR-NOTE.patch` | Note | **REJECTED for this round** (see below); preparation items 64 to 4,096 |

Ledger settled once per crossing and moving buffers: not patched; I found no re-copy to remove, and the settlement is framework behaviour I have not measured.

## Expected gain

| Phase | Gain | Calculation |
| --- | --- | --- |
| long, patch 4 | turns 969 to at least 179, up to about 3.9 s of 16.7 s | floors at 1 MiB per turn: copy 176.5 MB gives 169 turns, release 187 MB gives 179, capacity 209 MB at 16 MiB gives 13. (969 - 179) x 4.9 ms = 3.9 s |
| long, patch 3 | none claimed | same items; fewer ledger posts, cost unmeasured |
| images | none | its turns are not item-shaped; only patch 1 bears on it |

The 3.9 s is an upper bound under three assumptions: the turns are item-bound (inferred), a browser turn costs Note's 4.9 ms receipt (measured on a stored load, not this route), and the decode work per turn still fits the 4 ms wall (unknown).

## Laws

In patch 3, `a_small_file_decodes_alike_under_every_turn_item_grant`: item grants 1, 87 and 65,536 open the same snapshot as a cold decode, and a cancelled decoder yields on its next turn. Step size is varied as items, the unit the turn bounds. Patch 4 updates the policy law.

## To settle it

One run that adds turns and items to `OpenCost` for `long.pdf`, before and after patch 4, proves or refutes the item bound. Only with your word.

## After the release: time slice before more preparation items

Note rejected patch 4: the docstring of `INTERACTIVE_COMPONENT` says preparation and close are not time-sliced, so 64 is their only bound on responsiveness, and the grant applies to every app. Order: first a slice with a check for input and Cancel in preparation, then the higher number, with a test that a click during preparation is answered within one slice.

Does a slice exist there today? Read:

- **Typed operations: yes, between units.** The worker drive (`🧵️instance/👷️jobs/📥️staging/🧾️typed-operations/🦀️.rs:74`) and both publication loops (`📬️publication/🏃️mounted-run-and-pump/🦀️.rs:256,367`, `🔁️stall-witness-and-unit-advance/🦀️.rs:64-65`) use the preparation grant and stop on `should_yield` or the 4 ms wall.
- **Not covered by what I read:** command ingress limits (`⚛️reactor/…/🛂️manifest/🦀️.rs:211,382`), mounted snapshot reads for rendering (`🖼️render/📥️staging/🪟️projections/🦀️.rs:216`, `🪢️members/…/🖼️render-surface/🦀️.rs:137`), store construction (`🔌️plugin-app-impl/🦀️.rs:379`) and the interaction unit (`📬️typed-operation-unit/🦀️.rs:239`). I did not establish a time bound for these.
- The wall is checked between units only; one unit is bounded by its grant, not by time. The code comment at `👷️job/🦀️.rs:259` records that no measured pump run stopped on the wall, only on items, phase items and stage.
- The guest is single-threaded: a click is seen when the turn returns, so "answered within one slice" means the turn has to end within it.

## Phase split: one command

`T/open-profile.ts` (the tap and the receipt and turn counts follow Note's `reload-profile.mjs`), from the repo root:

```
PDF_PANE_URL=http://127.0.0.1:6274/ PDF_BROWSER_SLOTS=3 sh "$T/run-one.sh" open-today open-profile long
```

On a new engine with function names add `OPEN_PROFILE_TRACE=1` and the files `long images`; `open-profile-read.py` then splits the guest time into transfer, decode, digest, snapshot, genesis, store write, first render and thumbnails with the top 15 functions each. Expected: about 1 minute for `long` alone without trace, about 8 to 10 minutes for both with trace (the refused image file alone takes 3 minutes; reading the traces takes a few more).

Without names the page shows only: transfer, import as one block, first render, thumbnails. Missing today:

- no line at the start or end of a job stage or decoder phase (`set_stage` is not logged), so decode, digest, snapshot, genesis and store write cannot be told apart;
- no work units per turn reach the host;
- no mark for the store write or for first render done (taken from the painted canvas);
- the overflow line carries `file:line` and both operands only in an engine with `2-overflow-names-its-site-DIAGNOSTIC.patch`.

Checked: `open-profile-read.py` ran on an existing trace (it correctly reports that the engine has no names). The TypeScript was not type-checked; `repo tools exec … build` refused the path.

**Run on today's engine (2026-12-25):** queued once against `http://127.0.0.1:6274/` and not yet started: `T/🗑️generated/browser-limit` allows one sweep at a time and another run holds it. It is detached; its wrapper output goes to `T/🗑️generated/open-today.run` and the table to `T/🗑️generated/open-today.log` and `T/🗑️generated/open-today/long-phases-page.txt`. The page part of the script has not run yet.
