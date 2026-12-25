# 🤝️ Raster U4: conflicts between several people (`feature-conflicts-on-l1.patch`), 2026-12-24

28 new and 37 changed files. Applies to `/private/tmp/l1` without rejects (`patch -p1`). **All Rust is uncompiled** (no cargo,
no build, no playground). Nothing was seen running.

Short names: `S` = `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store`, `R` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`,
`M` = `R/🧬️schema/🧬️mutations`. Line numbers are of l1, read, not run.
Merge policy: see `proposal-keep-refused-edits-2026-12-24.md` (+ `…-on-l1.patch`, not part of this patch) and
`note-store-merge-owners-2026-12-24.md`.

## 1. How a changed base is handled today
- Remote edits are inserted by HLC and the suffix is replayed (`S/⚙️engine/🧳️bundle/🦀️.rs:660,758,805`).
- Per edit: a message the merge policy rejects **quarantines the whole edit** (`S/🔁️replay/⏩️replay-owned-state-operations/🦀️.rs:170`).
  `Normal` rejects Error and Fatal (`📡️replication/🧾️wire/🦀️.rs:198`); target-missing and target-mismatch are Error
  (`🎮️mutation/🚦️outcome-and-message/🦀️.rs:48`). Warnings are applied and flagged `Degraded`.
- A quarantined **remote** edit is not put into that replica's history; it lives only in the local `Conflict`
  (`bundle:864`). A quarantined **own** edit stays in the history but is left out of the fold (`S/📒️ledger/🦀️.rs:659,674`).
- `resolve_conflict` Accept/Discard (`S/⚙️engine/🎞️live/…/🛰️history-lane-commands-and-outbound/🦀️.rs:236,273`) is **local**: nothing
  is announced. The merge policy is a per-replica setting that changes what is quarantined.
- The unasked notice exists only for degraded and failed replays (`⚖️merge-notice/🟦️.ts:8`); quarantine shows as a badge in
  Settings › Conflicts.
- What the author had seen (`envelope.observed`, `S/…/📒️store-log-operations/🦀️.rs:322`) is dropped once the envelope becomes
  an edit. Locally authored edits carry no causal dependencies (`S/📒️ledger/🦀️.rs`, `next_edit`).

## 2. Raster cases before this patch
"Later/earlier" is HLC order. Replicas with the same policy show the same picture for edits against edits; after a history
step (undo, withdraw) removed a target they can differ (see the proposal).

| Case | Today | Silent? |
|---|---|---|
| Stroke on a layer somebody deletes, delete later | stroke applied, then removed with the layer (`M/🗑️delete-layer/🔺️diff:12`) | **lost silently** |
| same, delete earlier | stroke refused and quarantined (`target-missing`) | badge only |
| Two moves / renames / opacity / visibility / blend / style / clipping / alpha-lock / adjustment kind of one layer | both applied, later wins (`M/↔️move-layer/🔺️diff` has no guard) | **lost silently** |
| Two reorders, two resizes | later wins (`M/🔀reorder-layers`, `M/📐resize-layer` unguarded) | **lost silently** |
| Stroke after a rotate / flip / crop of the image | applied at the old pixel coordinates (`M/🖌️paint-stroke`: points are image pixels) | **moved silently** |
| Stroke before a rotate / flip / crop | stroke turns with the image | kept |
| Stroke against move or transform of the layer | both kept (stroke is layer-local) | kept |
| Two strokes, fills, filters | both applied in order | kept |
| Two transforms (`M/📐️change-layer-transform/🦀️.rs:17`, `expected`) | second quarantined | badge only |
| Two masks, two pixel replacements, two text/shape edits, two canvas changes (`expected` guards: `M/🎭️change-layer-mask:22`, `M/🎨️change-layer-pixels:24`, `M/🔤️change-layer-content:32`, `M/🖼️change-canvas:16`) | second quarantined | badge only |
| Same in r6 (tiles, witness): stroke after a rotate / crop / resize | the witness is for another input, so the stroke is **recomputed** on the new image at the old coordinates (`tile-edit`, `paint-stroke` in r6) | **moved silently** |
| Any edit inside a group somebody deletes | as for delete | **lost silently** if the delete is later |
| Canvas size against painting | both kept | kept |

## 3. Rule (built as `detectConcurrentEdits`)
"Concurrent": different authors and neither had seen the other. Applied automatically = what the history does anyway, plus
the grid correction. The question goes **only to the person whose work lost**; others see the entry with *Show*. No dialog.

| Case | Applied | Notice | Answers |
|---|---|---|---|
| removed (work on a subject somebody removed) | removal | yes | Show, Keep mine (withdraw the removal), Keep theirs (withdraw mine), Keep both (withdrawal as alternative) |
| overwritten (same register, different value) | later value | yes | same four |
| refused, still in the history | theirs | yes | same four |
| refused and quarantined (default policy) | theirs | says it cannot be brought back | Show, **Dismiss** |
| stroke after a rotate / crop / resize its author did not know, can follow | **moved to the painted pixel** | announced | nothing to answer; restorable in the history |
| same, cannot follow (uneven resize, selection, split stroke, written region, seed cropped away) | **withdrawn** (refused) | "was not applied" | Show, Dismiss |
| same, but not certain the author did not know (3+ people) | left where it is | "may sit in another place" | Move to its place, Keep mine / theirs / both |
| compose+compose, different registers, equal values, seen before acting | both | none | |

- Every answer and every automatic correction is an ordinary history edit (withdraw, or superseding the stroke's inputs),
  through the existing verbs and session band. Shared, visible, restorable. No new mutation, no new verb, no schema change
  of the document.
- The correction is computed from the input the stroke was made with: all rewrites in effect composed, those the author knew
  taken back. Turns and crops are exact; a uniform resize scales path and brush and rounds to the 1/64 px grid points
  already use; an uneven resize is refused. There is no flip operation on the image grid.
- "Certain": everything the author had seen of others came from the person who rewrote the grid (always true for two).
- If the rotation is withdrawn later, the moved stroke gets a new correction back.
- "Keep both" leaves the notice open for people who stay on the trunk.

## 4. Built
- **Pure detection** (framework): `🎠️kernel/📜️history/🤝️concurrent-edits/{🟦️.ts,🦀️.rs,🗣️answers}`, schema, 23 shared cases,
  answer sentences shared by both shells (`🧫️concurrent-edit-answers`), grid-rewrite chains, choices, plans, automatic rule.
- **Wire**: `HistoryPatch.concurrency`.
- **Records** (Rust): `StoreLog.observed`; `🔌️plugin/…/📥️staging/🤝️concurrency`; hooks `ArtifactApp::concurrent_touches` and
  `concurrent_correction` (defaults: semantic kind on the conflict target; no correction).
- **Raster**: `R/✏️editor/🤝️concurrency` (registers per edit, 12 cases) and `📐️grid` (affine correction, 19 cases, twins).
- **React shell**: band, list, automatic move, EN/DE, keyboard, notes on layer and history rows, and a **per-device memory**
  (`ShellScope.storage`, key `semio.concurrency.v1.<document runtime key>`) of the records behind open notices and dismissed
  ones: notices survive a reload and close when the history shows them answered. Nothing of it enters the document.
- **wgpu shell** (four new staging files): the same notice, one at a time with a *Next notice* button, hits, live node,
  subfooter height. An answer sends the plan's first verbs; the person accepts and finalizes in the session band.
  **Missing against React:** automatic correction, reload memory, names of people (actor ids), rows marks; Keep mine/theirs
  on a split stroke withdraws only its first part.

## 4a. Item "no notice for something already seen with three or more people": not closed
The history does not hold what an author knew: `MutationMeta.dependencies` is empty for local edits, `base_version` does not
cross the wire, `envelope.observed` is one operation id and is not stored with the edit. So a notice can still appear for
something its author had seen (never the reverse), and automatic correction is withheld whenever that is possible. Fix:
persist the causal frontier per edit (`MutationMeta` and the envelope); it needs the store owners (see the note). Filling
`dependencies` instead was rejected: a dependency on a quarantined edit would hold every later edit back.

## 5. Test results (bun 1.4.2 from the workspace cache)
| Suite | Result |
|---|---|
| `🎠️kernel/🧪️tests/🧪️concurrent-edits` (Ajv, every record order, SQLite oracle incl. corrections) | 6 pass |
| `R/✏️editor/🤝️concurrency/🧪️tests` (2 and 3 users, exhaustive interleavings, moved strokes) | 9 pass |
| `R/✏️editor/🤝️concurrency/📐️grid/🧪️tests` (fixtures; 6,603 pixels against **sharp**) | 3 pass |
| `🛠️ShellHelpers/🤝️concurrent-edits` under **vitest + jsdom with the real `@semio-tech/ui-react`** (keyboard included) | 11 pass |
| `🎠️kernel/🧪️tests/🧪️history-patch` (existing) | 2 pass |
| `🛠️ShellHelpers/⏪️time-travel` (existing, same vitest setup) | 66 pass, 3 fail, 1 file without a suite |

- Sweep: up to 13,267 schedules / 1,612 histories / 3,259 notices; same picture and notices on every replica, SQLite names
  the same losers, every loss computed from true knowledge has a notice, every answer closes it. Moved strokes: 319 in the
  2- and 3-user schedules, each on the painted pixel where the correction was certain, identical on all replicas.
- The 3 failures are the `📐️geometry` real-browser layout law ("reviewing" rows, dock visibility). That test renders only the
  two existing bands and reads one class string from `ShellHost`, which this patch does not change. **Not compared with a
  baseline** (l1 has no `node_modules`).
- Test setup, because `node_modules` of the copy is the live tree's: `@semio-tech/framework` aliased to the copy; the checked-in
  **generated styling tokens are stale in every tree** (`STYLING_MARK_PALETTES` missing), so the real UI package does not load
  without freshly rendered ones (injected at test time from `renderStylingArtifacts()`; no file left changed).
- `tsc` over the closure: errors only from that mixed module graph or older code; none in a new file or a changed line. Not
  compared with a clean baseline.
- Rust tests written, **never run**: detection, answers, raster touches, grid. None for the record gathering or wgpu.

## 6. Open
1. **Compile.** Most guesswork: `📥️staging/🤝️concurrency/🦀️.rs`, the four wgpu staging files and their mounts, `StoreLog`
   field (memory-witness laws), trait hooks, the added `stdio-semio-image` dependency of the raster editor crate.
2. **Decision with the store owners:** keep refused edits (proposal). Until then they can only be dismissed.
3. Causal frontier per edit (4a). Derivation is per session; after a reload only remembered notices remain.
4. **The correction needs the author's client** (or somebody pressing *Move*): until then others see the stroke misplaced,
   with the notice. It runs a short history-edit session, visible in the band; painting during it is refused by the existing
   session gate (not measured).
5. **r6:** `raster_grid_step` reads the source size from the l1 inverse (`ChangeLayerPixels` + `AddLayerAsset`). r6's inverse
   is `SetLayerImage`; adapt that one function (and the TS `rasterGridStep`). The correction itself changes only the stated
   coordinates, so r6 recomputes the stroke from them. r6's symmetry strokes are refused.
6. Records are rebuilt for every history patch once two people edit (capped at 1,024). Cache by store generation.
7. Not seen running: band, layer-row mark, `historyEditInput` with a whole array as value, the drivers against the real
   session, automatic move.
8. Refused detection reads the history view's rows, which list a bounded number of mutations per edit.
