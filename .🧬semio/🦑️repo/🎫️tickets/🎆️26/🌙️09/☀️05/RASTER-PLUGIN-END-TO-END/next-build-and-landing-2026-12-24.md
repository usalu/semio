# 📌️ Next build + landing: ready but not applied (2026-12-24)

`/private/tmp/l2` and `p6/app` stay untouched until the website component is linked for good. Nothing is written to live.

| Item | State | Next build (l2) | Landing |
| --- | --- | --- | --- |
| `law-bare-identity-reexport-on-l2.patch` (test build of the load-grant sweep) | read, not compiled | apply | in the plan (`AFTER`) |
| `image-limits-on-l2-2026-12-24.patch` (raster-build, sha256 `f7ea2d7e…`; budget now 73,400,320 bytes, carries the text-to-constant law; **replaces** `raster-image-limit-notice.patch`, do not apply that one) | not compiled; dry run clean on l2 | apply at the next freeze | in the plan |
| `transient-notice-withdraws-unavailable.patch` (the notice-retry failure) | by reading, **not run** | TypeScript only | in the plan |
| `/private/tmp/l2/🌎️hub/Cargo.lock.orig` | leftover of a patch run, in no manifest | delete | does not land |
| colour's undo law, `worker-turn-undo-law.patch` (`-l3` for l3) | waits until it compiles | then | then |
| colour's import rebase | later, no patch here yet | - | - |
| live's generated styling tokens | generator not run since the source changed | - | run before the type check, see below |

## Styling tokens (cause of the `view-aids` failure)
`ui/🎨️styling/🤖️generated/🔤️tokens/🟦️.ts` (12-22) lacks `STYLING_MARK_PALETTES`, which `📽️projection/🟦️.ts` (12-23) emits and `🌓️theme` imports. The folder is git-ignored; live only needs the generator to run. **Not run.**

```bash
repo run @semio-tech/ui-styling-tokens:generate
```

A read-only preview (in the merged copy, compared with live) says it rewrites four files: `🤖️generated/🔤️tokens/🟦️.ts`, `🤖️generated/🌓️palette-theme/🎨️.css`, and the committed `🔤️tokens/🦀️.rs` and `🔤️tokens/🐍️.py`; nothing is removed. The Rust file is a build input: run it before the type check of live + merges, not between that check and batch 2.

## Type check of live + merges
TypeScript and Rust, after the website component, on the coordinator's go, alone on the machine with 4 GB. Then `checked` and the batches (`landing-l2-2026-12-24.md`).

## Version 2 (`/private/tmp/l2n`, frozen 14:13)
l2 (13:28) plus `image-limits-on-l2-2026-12-24.patch`, `long-operation-rebase.patch` (`4dcfa6fe…`, since renamed away; the exact delta is `l2n-delta-on-l2.patch`, 24 files), the notice patch and the bare-identity re-export; `Cargo.lock.orig` removed. Manifest `landing-l2n-2026-12-24.manifest.json`, check `freeze-l2n-2026-12-24.py check`. **Not compiled.**
Not in: `long-operation-rebase-followup.patch`, `…-with-anchor.patch` (content: not in), the downscale patch.
Landing: `landing-l2n-merged-2026-12-24.py` (prepared; `plan` only after version 2 passed the browser test).

If the mounted-tests split goes on top of l2n: it rewrites `mounted/🧪️.rs` and drops the `🔁️import-rebase` include; regenerate with `mounted-tests-split.py` or add the line (content).

## Open stop for batch 2
Editor `lib-test` is over the crate byte limit (8,814 bytes in l2n). No visibility is widened for it (coordinator). Solution: `🎞️reserved-import` as its own crate, in l3 first (`reserved-import-crate-for-l3-2026-12-24.md`). The landing tools stop batch 2 while the planned editor still mounts `mod reserved_import`. A limit refusal by l2n's test build goes to the coordinator with the exact message.

## Nits on `json-import-combined-budget` (content: in, by reading; l2n stays frozen)
- The app law counts layers only; assert `raster.import.image-too-large`.
- More than 66,977,792 bytes incoming into an empty document is refused by the per-edit limit, with the "together with the images already in the document" text.

2026-12-24 afternoon (raster-build): split done in l3 as `semio-s-artifact-raster-raster-reserved-import`, **not compiled**; editor lib-test 176,109 bytes there. It is not in l2n or the landing plan yet, so the batch-2 stop stays until it is brought over. `editor-session` lib-test is 230 bytes over in l3 (was already).

`transpile-receipt-optimization-on-l2n.patch` (website session, f7534dd6…, TypeScript only) added to l2n afterwards so that publishing with `SEMIO_WASM_OPT=0` is admitted; its tests have not been run.

`surface-paint-transform-split.patch`, colour queued laws and undo patch are in l2n (frozen 15:02). **Open for landing:** live `semio-framework-surface-paint` is 4,630 active lines (limit 4,000) and the split patch does not apply to live.

## Separate small landing: live surface-paint over the line limit
`surface-paint-split-on-live.patch` (3dc6f435…, 33 entries: 23 changed, 9 new, 1 deleted) against live as of 15:03: document, compositing and stroke crates (the l3/l2 cut), 4,630 -> 3,560 active lines; applies with no failure (15:12). Not type-checked (no lane with these dependencies), locks untouched, **not written to live; waits for the go**.

live (15:28): of the 11 surface-paint errors live has only the two `transform.modifiers` ones (view-aids reads a private field); the live split patch fixes them.

## Machine slot 4: one tree for both checks
`/private/tmp/lv` = live 15:27 + `surface-paint-split-on-live.patch` (stage A), **uncompiled**, without `node_modules`. Stage B: `lv-both-checks-2026-12-24.py <out>` (plans from l2n and overlays). Stage B stops today on 4 conflicts in `ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx` (live 10:08 against the version-2 dialog; content). Blocker g1-m18-890 tells live owners that the split exists.

l2n 15:35: style generator run (four token files, identical to p6). Live needs the same: `repo run @semio-tech/ui-styling-tokens:generate`.

l2n carries two build-only removals in `♾️infinite/🌍️world` (half of another terrain change; live is further). **They must never land**: the l2n landing tool keeps that folder as live.

15:48: `lost-mounts-on-live.patch` is dropped (content: the authors' own mounts landed in live 15:42/15:46); batch 2 is empty. The recovery port stays in batch 3.

15:52: the l2n plan now builds (content`s scope merge ported, two one-line conflicts in ShellHost resolved by inserting `supersedeGate`): see the landing-l2n manifest. Still not to be applied before version 2 passed the browser test and the type check.

16:02: site found two paint bugs in version 1. Offset: `guideGeometry` wrote `matrix(a b c …)`, which CSS drops; fixed in l2n (`preview-transform-css-on-l2n.patch`, applies to p6 too; live has the same line). Stroke not committed: cause not found yet, asked site for observations.

Store law `bound-transaction-law.patch` (never compiled: l2n has no crate registry; run stopped, the store path is not the stroke fault) is in l2n for the landing. `window-topology-token-release-on-l2n.patch`: a release build never removed the token inside `debug_assert_eq!`; live has the same line.

20:43: take `one-operation-limit-laws-on-l2n.patch` (content; tests and fixture only) at the next opening of l2n, not before the 21:15 build.

## STOP before live: one operation up to 64 MiB is shareable (geometry, 2026-12-24 20:47)
`one-operation-limit` makes every operation up to 67,108,864 bytes go to the hub; before, one above 256 KiB stayed local with a notice. Do not land until the hub path is shown to take a 64 MiB edit, or large payloads go as blob references, or a transport limit with that notice exists. Read so far: the hub outbox sends a larger edit alone and whole (batch budget 131,072 is for several edits); `🌎️hub` sets no websocket message or frame size (the library's default then applies, not verified here); database row and hub admission budgets not read; the outbox's own earlier failure was `DB I/O aggregate admission exhausted`.

## First items of the freeze AFTER the 21:15 build
1. `undo-follows-person-on-l2n.patch` (colour; actor identity format: must be in before the site is published; dry run on the final 21:15 freeze clean).
2. raster-site`s second-tab fix, if it arrives (also identity).

## Added 20:55: contents of the build after the 21:15 one

- `undo-follows-person-on-l2n.patch` (18 files, sha 9b1ad469): undo after a reload. Must be in before the site is published, because it changes the actor identity format. Uncompiled.
- Second tab: the first tab drops its next stroke (raster-site). Same identity model as above: stable person per browser, session per tab.
- Import Document trap `out of bounds memory access` (colour, waits for the trap stack).
- Batched pixel steps on the import path, if content finds any.

## Added 20:55: landing in live

- Stop: `one-operation-limit` needs the hub's accepted message size checked first (websocket, request body, database row, admission budget).
- Older fault, hub only, not caused by this work (colour, by reading): the worker's pending-edit queue never sends an earlier session's unsent edits. Edits made offline shortly before a reload could therefore never reach others. Verify and fix with the identity patch, before or with the landing.

## Landing batch 0 (its own, small, first): staged births leave fields unwritten
`staged-birth-missing-fields-on-l2n.patch` (`patch -p1`; dry run clean on l2n, l3 and live per coordinator). `ToolOperations.held_view_lanes`/`held_view_lane_ticket` and `TimeTravelLedger.unfunded_turns` were never written; reused memory then traps the instance on drop. An old framework fault, in live for all plugins. Not yet compiled or applied to live.

## Next l2n freeze (collected, NOT frozen yet: waits for content`s import speed patch)
In l2n: undo-follows-person-on-l2n, dropped-stroke-notices-on-l2n, every-field-born-law-on-l2n, paint-target-selection-on-l2n.
Paint target (geometry): a domain with an empty or no selection now reads the app`s fallback (raster: topmost visible unlocked pixel layer), never persisted. Not "nearest" after a delete. A deliberate Clear Selection also shows the fallback, so selection commands (Delete) act on it; existing laws that expect an empty selection may need updating. `document_open_selection` is now redundant for raster: remove in l3.

## FINAL freeze for this build: 22:36, 720 rows (type check of the component graph clean, 805 crates, test crates not checked)
Waits for the next freeze: `computed-once-on-l2n` and `intent-waits-for-admission-on-l2n` (authors: after 23:00), `jpeg-runs-on-l2n` (content`s revision not arrived), `refused-command-stale-law-on-l2n`, the two distribution patches (+ trimming site-only.patch). Open from geometry: overlay suites not run; many-steps loop; archive budget decision; group/merge "No layer selected".

In l2n after the final freeze, not frozen: `many-steps-per-visit-on-l2n` (design: many-steps-design-2026-12-24.md), `start-on-brush-on-l2n` (guest default tool; the toolbar does not highlight it).
