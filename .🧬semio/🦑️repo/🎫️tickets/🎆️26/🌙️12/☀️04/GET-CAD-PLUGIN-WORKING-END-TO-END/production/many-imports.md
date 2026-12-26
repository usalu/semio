# 📥️ Many imported solids

Marks: **M** measured, **C** counted from the code (not executed), **R** read only.

## Measured: site-v18c (:8803), OBJ of separate boxes, headless Chrome, one run each, load average 5 to 16 (`many-import-count.mjs`)

| Boxes | arrive | reload | undo | redo | stored archive |
|---|---|---|---|---|---|
| 0 | | | | | 10,014 B |
| 25 | 10.7 s | 12.9 s | 0.5 s | 0.5 s | 176,370 B |
| 50 | 17.9 s | 19.1 s | 0.7 s | 0.8 s | 339,332 B |
| 100 | 36.8 s | 34.2 s | 1.0 s | 1.4 s | 668,121 B |
| 200 | 86.3 s | 73.0 s | 1.2 s | 2.3 s | 1,327,126 B |

- **M** Bytes are linear: 6.6 KB per box.
- **M** Arrival per added box 0.29, 0.38, 0.50 s; reload per added box 0.25, 0.30, 0.39 s: a large constant per box that also grows. Not quadratic alone up to 200.
- **M** The same reload of 500 drawn boxes (one model member) takes 24 to 27 s (`open-speed.md`): an imported box costs about five times a drawn one.
- **M** (earlier, higher load) 300: reload over 200 s; 400: nothing after 300 s; 500, 600: stall fault.

## Per phase

| Phase | Stores, publications for N boxes | Cost in N | Evidence |
|---|---|---|---|
| Conversion | none | linear: one part per step, one mesh cloned per part | R |
| Admission (`cad_model_entries_emit`) | N+1 child preparations, N `CreateBrep` + N element inserts | linear (genesis pack per child); the fresh-id check is N x B, negligible. The pack is one unsliced step | R |
| Publication: per child | N new brep stores, N lanes, N receipts, N content entries, N graph edges, 1 model edit, 1 parent edit | linear in units per child; content root copies are fixed size (32 + 32 slots) | R |
| Publication: ownership graph | 1 | **quadratic**: `prepare_owns_group_edge` sorts each new edge in by one adjacent swap per unit; `push_front` hands the time-ordered ids over newest first, so about N²/4 to N²/2 units (200: 10 to 20 thousand; 500: 62 to 125 thousand) | C |
| Publication: revision digest | 2 edits | linear in edit bytes, one byte per unit, two passes (patch 54) | R |
| Saving | N+2 histories in one archive | linear, 6.6 KB per box | M |
| Loading | N+2 member opens one after another, each its own store, history, snapshot | per member constant about 0.25 s end to end, growing to 0.39 s at 200; the growing part is not identified (needs the named v19 profile) | M, cause open |
| Undo, redo | 1 group over N+2 members | about 10 ms per box, linear within the noise | M |
| Stall at 500 ("4096 publication units without moving its ladder") | | a unit that answers without progress; which one is **not found** by reading; did not recur natively | open |

## Child stores have no edits

**R** A born brep child holds only its genesis pack, so patch 54 helps the parent and model edits (on reload and publication), not the N member opens. **Estimate:** 54 will not bring 100 imported boxes far below 30 s. To be measured on v19.

## Limit for patch 35 (v18c numbers, redo on v19)

**M** 50 boxes reload in 19 s, 100 in 34 s. Interpolated: **80** imported solids reload in about 29 s on this loaded machine. 512/1,000 is six to twelve times too high.

## Design (not built)

1. One import makes **one** brep child holding all its solids (ids made unique per object), not one per object. Elements keep `GeometryRef::Brep{brep_id}` = that child and name their solid with the existing primitive set `{slot: solid, primitiveId}`.
2. No schema change. Documents of v15 to v18 have `primitiveId == brep_id` or no selector and compose exactly as today.
3. Composition, kernel solids, tessellation: key geometry by (child, solid); one pass splits a shared child once per revision.
4. Edit: move/rotate/scale change the element only. Fillet, boolean, reshape give that object its own child (existing `own_topology`) and drop the selector: copy on write, the others are not copied. Delete removes the element; the shared child stays. Vertex/face moves are leaf edits of the shared child.
5. Undo/redo: one group over parent, model, one child.
6. Export/copy: whole-document JSON writes the shared child once; selection export and clipboard cut the solid's subset (`selected_spatial_topology`).
7. Limits: members are no longer the bound (1,000 boxes are 2 members); check the member genesis/envelope bytes for a child of several MB first.
8. Laws: fixture of N separate boxes; topology of every solid equal to today's per-child import (and OpenCASCADE volumes); move, fillet, boolean, delete, undo, redo, reload; v18 document with per-solid children opens equal; member count stays 2 at 500.

Estimate, not measured: 500 reopens in about the time of 500 drawn boxes or less (under 25 s today, 15 s needs 54 plus the load work of `open-speed.md`). Arrival under 20 s has to be shown by counting the prototype.

## Build (approved 26 Dec): `next-guest/70-shared-import-topology.patch`

**Not compiled and not run**: the build turn (after a3ba, a93f) has not come. Dry run clean on `~/.sbc/s`. Work tree `~/.sbce/s`. No prototype count yet.

Built: one topology child per 256 imported solids; element carries the primitive `{slot: part}`; record ids prefixed `n~`; in memory the handle is `child#part`; composition cuts each part out and re-tessellates only parts whose content changed; fillet/boolean/reshape give the object its own child; export keeps the sharing, selection export and paste into another document take only the chosen parts.

Laws written (one): sharing, each object its own solid, reopen, delete and undo, export and import keep the sharing. **Missing**: duplicate, array, copy/paste, move, fillet, boolean, groups, hide, colour, STEP export of old and new solids mixed, old-document fixture, OpenCASCADE volumes, 500.

Answers to the review notes:
1. Bounds [R]: nothing on the birth path seen below the 64 MiB member envelope; the genesis input is copied 64 bytes a unit; 256 solids are about 1.7 MB at most. Not read: the deadline of the member open request. Proof waits for the build.
2. A shared child is **never** dropped by delete, also when all its solids are gone (a single-solid child is not dropped today either [R]); only undoing the import takes it out of the document. A mostly deleted import keeps nearly its full weight. Possible addition, not built: the delete that removes the last user of a child also removes the child, in the same step.
3. A copy in the same document refers to the same child and part; editing the copy's shape gives it its own child.
4. Picking is per object; selection does not recompose [R].
5. The N² insertion runs only when a group is published, never on open [R: its one caller]; old documents do not profit, and new imports have 1 or 2 children. No separate patch proposed.
6. The stall is not explained; no new time bound for a refusal was built.

Patch 35 and patch 70 both change the transform tool: with 35 applied first, one hunk of 70 fails; 70 has to be refreshed on the tree that holds 35 before the build.

## Laws added (none compiled or run)

In `🧪️tests/📥️import-and-progress` (module `shared_topology`), with the fixture `next-guest/70-v18-three-boxes.bin` (stored by the shipped v18c guest, `v18-fixture-run.mjs`; copy it to `🧪️tests/🧫️fixtures/🗄️v18-imported-boxes.bin` when applying patch 70): old child-per-solid document opened, edited, saved, opened; copy shares and takes its own child on fillet; fillet and union among many; group, move, colour, hide; delete all one by one and undo; STEP of old and new solids mixed and two JSON round trips; turns of 500 against 125 solids (at most 4.6 times).
Tool ids and texts in them (`SetRadius0.1`, the patch field `color`, window id) are taken from the source and not yet proven by a run.

Added since: difference, linear array, paste into another document (checked at its entries, not published). OpenCASCADE reads the mixed STEP with `check-mixture-step.mjs` after the law ran with `SEMIO_CAD_STEP_OUT`; not run.

## Later cleaning (not now)

Compaction of a document: drop topology children, or parts of them, that no element refers to and no undo needs.

## A refusal's reason (open)

The guest already ends a publication that makes no progress (4096 units) and sends a fault with a code. The page shows "could not be opened as a document" for any import failure (`ShellHost/host-effects/document-load-effects`, `import-failed`): showing the fault's own notice is a page change, not made. The guard does not bound a publication that progresses slowly.

## Progress and cancel while a group is published (`next-guest/71-group-publication-progress.patch`, not compiled)

Read: the progress row and its Cancel button are listed only while the worker runs (`terminal_seen` hides the operation), so **during publication the import's cancel cannot be reached**. The cancel request itself is still honoured then: the group publication checks the cancellation lease every unit and closes without committing. Patch 71 keeps the row while a child group is unpublished, counts publication units and redraws every 256. No law yet (it needs a stepped real group publication); to be written at the build turn.
The page's reason for a failed import is patch 56 (af140).

## `next-guest/35b-import-limits.patch` (on 35; for v19)

Numbers in one place (transform tool): `CAD_FOREIGN_IMPORT_OBJECTS` 100, `CAD_FOREIGN_DOCUMENT_OBJECTS` 200 (and the law fixture `partLimits`). Parsed with `rustc -Z parse-crate-root-only`, not type-checked, no law run. Patch 70 must be refreshed on 35 + 35b and then lifts these numbers.

Patch 70 is now refreshed on 35 + 35b (dry run clean, parsed, not type-checked). Under it the two limits count solids, not children (`cad_owned_solids`), so numbers and notices stay true; v20 raises the constants after measuring. Its turn law compares 25 with 100 solids (500 is over the import limit).

## 27 Dec: turns of an import, and where its time goes (measured; `import-turns-run.mjs`, one run each, load 7 to 9)

| Case | v18c arrive / turns | v19 (named) arrive / turns |
|---|---|---|
| 100 objects of 1 box | 40.5 s / 77 | 41.3 s / 64 |
| 1 object of 100 boxes | 53.5 s / 92 | 58.8 s / 89 |
| 1 object of 50 boxes | | 30.3 s / 57 |

- **Not a turn per unit, not waiting on the page.** 11 to 15 `continue` turns of about 4.6 s each hold 97 % of the time: the guest computes. That a turn runs 4.6 s (the quiet slice is 8 ms) is a fault of its own: nothing, Cancel included, is heard meanwhile.
- **V8 profile (v19, names):** about two thirds of the CPU is **opening the new brep child from its own genesis** (`SemioMembersOpen` → `OriginalRecordMemberSnapshotOpen`, metered native receiving field by field): 19 s of 30 s at 50 boxes, 37 s of 58 s at 100 boxes. Self time is spread over the ledger's bookkeeping (grants, remaining, return budget).
- **One big child costs more than many small ones:** the same 100 boxes take 58.8 s as one topology and 41.3 s as 100. **Patch 70 joins topologies and must therefore not ship on the assumption that it makes arrival faster**; it has to be measured built, and may be slower until the open is cheaper.
- What would help (patch 74, not written): do not decode the genesis that the same turn has just encoded (hand the typed snapshot to the member), or make the metered decode cheaper per field.

## 74 and the long turns: sized by reading, nothing written

- **The shortcut exists in the store** (used when a document is replaced): `LocalMemberGenesisStage` / `MemberGenesisSourceAdmission` open a member from a typed snapshot, compare the request's bytes with the canonical envelope in 4,096-byte steps, and decode nothing. It is what decision 1 asks for.
- **Using it for births is large**, not a patch to write blind: the typed snapshot has to travel through `ChildEmitGenesis` / `ChildEmitPreparation`, the private child group row needs a second open route with its own retirement custody, and every member kind of the factory (the stdio owner macro) needs the typed constructor. The decode per block instead of per field is no smaller.
- **Long turns** [R, not proven]: the typed-operation loops are bounded in time (slice `max(8 ms, turn/16)`, about 300 ms under a 5 s turn; quiet loop 8 ms; worker wall likewise), so turns of 4.6 s point at ONE unit that does not return: the member open's receive step is granted the turn's whole remaining fuel as work units and looks at no clock. Also, `turn/16` alone already allows 300 ms, six times the 50 ms wanted. To confirm: the per-turn stacks of `open-profile.mjs` on a recording of an import.

## `next-guest/75-background-slice.patch` (dry run clean, parsed, not compiled)

Background slice capped at 50 ms (`BACKGROUND_SLICE_CEILING_US`: typed-operation slice and worker wall; fixtures updated); the member open's receive step is granted at most 4,096 work units, so it returns and its pump reads the clock. Open: whether one indivisible decode action ever needs more than 4,096 units (it would then stay pending; the member-open laws with large members decide); no law of its own for the receive bound.
**Cost in turns, estimate from the measured CPU:** 100 boxes hold the guest about 58 s → about 1,150 turns of 50 ms instead of 90; at 20 to 25 ms per round trip that is **+25 to 30 s** on that import today (+40 %), about +10 s once 74 has taken two thirds of the work. A slice of 200 ms would cost a quarter of that. This is the price of 50 ms and should be decided knowingly.

## 74: parts, not written

It wires `InitialMemberStoreOpen::begin_local` (compares the envelope bytes with the canonical encoding of the pack, decodes no snapshot) into births:
1. `🏪️store/🚪️io/💾️binary/📸️export`: a constructor of `OriginalEncodedArtifactGenesis` from the pack this turn encoded and the snapshot it came from (the existing way to make one encodes the snapshot a second time), digest from the bytes, full decode and compare in debug builds.
2. `ChildEmitGenesis` and `ChildEmitPreparation`: carry the typed snapshot beside `initial_pack`, retired boundedly; never set for loaded, copied or remote bytes.
3. Private child group row: when the typed snapshot is there, admit `MemberGenesisSourceAdmission` and open with `begin_local` through a new `MemberFactory` method; brep first, the other member kinds answer "not mine" and decode as today.
Each part is retained-custody code whose errors only the compiler shows; it is written when a build turn can compile part by part.

## Decided (main): slice 200 ms, 75 only together with 74, both v20

Patch 75 now says 200 ms (a 2 s turn keeps its 125 ms share). **Still owed at the build turn, before 75 can ship:** the 4,096-unit cap must never spin. A step that stays pending without consuming anything has to be allowed more (double the grant for that request) or be split, with a law that gives a receive step an action needing more than the cap and sees it finish. Order: 72 (v19), then 74 and 75 (v20), after a70bbb51e112ff8cd's build.
