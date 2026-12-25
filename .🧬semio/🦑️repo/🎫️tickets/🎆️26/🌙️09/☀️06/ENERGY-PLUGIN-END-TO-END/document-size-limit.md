# 📏️ Energy document size limits

Read from source on 2026-12-23. No Rust compiled or run; no browser run. Sizes: `🐍️document-size-measure.py` (stdlib port of the pack encoder and of `semio_framework_deflate::deflate`; it reproduces the committed wire vectors of `pack-dynamic-integer-v1` (4 of 4 unsigned cases) and every compressed block round-trips through zlib). No committed Energy pack bytes exist, so whole-file sizes are not checked against the real codec.

`F` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `R` = `F/📺️renderer/🧑‍🎨engine/🧱️elements`, `A` = `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any`.

## Verdict

The premise does not hold for the model itself. **256 KiB is not a document limit.** It bounds one owned *member* of a document and the JSON envelope ingress. The Energy model is the document's parent pair (`parent_pack` + `parent_spr`), whose limit in the React shell is **8 388 576 bytes** (content, history and members together). The 128 KiB value is a budget only process3d applies to itself.

Imported weather adds the most bytes per edit (last section).

**A second limit comes first for many gestures: 8 192 operation identities per document** (`MUTATION_DAG_CAPACITY`, section "Two limits" below). Nothing warns about it, and the byte guard does not see it.

## Limits

| Constant | Value | Where | Applies to |
| --- | --- | --- | --- |
| `ARTIFACT_ENVELOPE_DECODE_MAXIMUM_BYTES` | 262 144 | `F/🏪️store/📦️codec/🧬️owned-schema/📄️decode-page-state-and-authority/🦀️.rs:5` | member envelope; envelope ingress (puzzle 3d/5d call it, Energy does not) |
| `ARTIFACT_ENVELOPE_RETAINED_SNAPSHOT_MAXIMUM_BYTES` | 131 072 | same, `:10` | only `process/…/📏️envelope/🦀️.rs:18` |
| `…_PAGES`, `…_CLOSE_ALLOCATION`, `…_RETAINED_VCS`, `…_RETAINED_FIELD` | 64 pages, 1 MiB, 1.25 MiB, 1.5 MiB | same, `:12-18` | derived from the first |
| `SAVED_MEMBER_MAXIMUM_BYTES_V1` | 262 144 | `R/🛠️ShellHelpers/💾️saved-state/📏️document-size/🟦️.ts:14` | member, checked by the shell before saving |
| `SAVED_DOCUMENT_MAXIMUM_BYTES_V1` | 8 388 576 | same, `:11` | whole archive in the React shell |
| `DOCUMENT_ARCHIVE_MAXIMUM_BYTES` | 80 MiB | `F/📡️spr/🧵️channel/📦️archive/🧬️schema/🦀️.rs:3` | guest load, store worker, cold pair |
| `DOCUMENT_ARCHIVE_HISTORY_LIMITS` | 80 MiB file, 1 MiB text | `F/🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs:55-69` | parent history on load |
| `ARTIFACT_STORE_EDIT_MAXIMUM_BYTES` | 64 MiB − 64 KiB | `F/🏪️store/🎮️one-item/🦀️.rs:23` | one edit |
| hub `CHECKPOINT_MAXIMUM_BYTES` | 64 MiB | `🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🏪️atomic-hub.rs:13` | hub checkpoint |
| `MUTATION_DAG_CAPACITY` | 8 192 identities | `🧰️framework/🔨️modules/📡️replication/🔗️causal/🦀️.rs:139`, `…/🌱️original-seeds/🦀️.rs:33` | operation identities of one open document |
| `natural_file::PAGED_MAXIMUM_BYTES` | 64 MiB | `A/✏️editor/📄️natural-file/🦀️.rs:13` | imported file |

## Measured sizes

The pack is deflated (`PackEncodeOptions::default`, codec 1). The history is not.

| Model | native JSON (compact; examples pretty as committed) | pack body, uncompressed | pack file |
| --- | --- | --- | --- |
| 14 BESTEST examples | 7.4 to 8.3 KB | 7.9 to 8.9 KB | 2.8 to 3.1 KB |
| office, 5 storeys, 5 zones | 21 KB | 21 KB | 4.3 KB |
| 50 zones | 165 KB | 170 KB | 18 KB |
| 200 zones | 647 KB | 668 KB | 63 KB |
| 500 zones | 1.6 MB | 1.66 MB | 150 KB |

Marginal bytes (uncompressed / deflated): zone 111/10, surface 284/12, window 373/15, constant schedule 26/3, daily schedule 273/12, weekly schedule 92/11. Repeated generated objects compress better than real geometry, so deflated numbers are optimistic. An office zone (6 surfaces, 1 window, gains, controls) is about 3.3 KB uncompressed, 290 B deflated.

For the 5-storey office with no history:

| Limit | zones (deflated pack) | zones (if stored uncompressed) |
| --- | --- | --- |
| 128 KiB | 437 | 39 |
| 256 KiB | 889 | 78 |
| 8 388 576 B | about 29 000 (extrapolated) | about 2 500 |

A native JSON file of about 20 000 zones already exceeds the 64 MiB import limit, so no import reaches 8 MiB.

## History growth of an ordinary large model

The history is in `parent_spr`, uncompressed, and only grows: each committed edit keeps its forward operations (binary) and one metadata row per operation; undo adds a transition and removes nothing. The writer stores **no inverse**: `history_edit_from_edit` sets `inverse: Vec::new()` (`F/🏪️store/🚪️io/📝️text/🛂️history-messages-and-persisted-validation/🦀️.rs:385`), and a load recomputes inverses by replay.

Bytes per edit are computed by the port (next section), not measured in a running system.

| Office | one-value edits until the save is refused (bytes alone) | drags of all zones (bytes alone) | what stops first |
| --- | --- | --- | --- |
| 50 zones | 34 026 | 100 | ids: 8 192 one-value edits, 27 drags |
| 500 zones | 33 489 | 9 | ids: 8 192 one-value edits, 2 drags |

So a large building is filled by bulk gestures (move a storey or the building, set a value on every zone), not by typing.

What happens then depends on the path:
- Local and folder documents do not become unopenable through the shell: the save is refused, the earlier saved file stays and opens. Edits made after the notice are not in that file; the React shell keeps the document unsaved, so closing it or reloading the page asks first. The shell warns from 75 % of the bytes in steps of 5 %.
- Hub documents: edits travel to the hub without this gate (the check only marks the status), so the history can pass 8 MiB. Whether such a document restores again is **not verified**; the hard limits there are 64 and 80 MiB.

## Two limits: bytes and operation identities

**Computed by the port** (`python3 -I 🐍️document-size-measure.py --gestures`), not measured in a running system. Bytes are what one committed edit adds to `parent_spr` (a string-dictionary frame and an edit frame, from the layout of `encode_edit` and `write_op_meta`; operations as `encode_wire_value`). The operation encoding reproduces the committed wire vectors; the history framing has **no committed vector to check against**, and identifier, timestamp and clock widths are assumptions. "Until 8 MiB" starts from the pack with an empty history. Undo and redo add bytes that are not computed.

**The identity limit** (read in source, not run). Every operation of a new edit is added to one set of 8 192 places (`🏪️store/⚙️engine/🧳️bundle/📤️message/🦀️.rs`, `prepare_original_outgoing`); the 8 193rd is refused with "original causal seed capacity is exhausted" and the whole gesture is not recorded. Each undo and each redo takes one place too (`…/🚦️cursor-admission-dispatch-and-apply-batch/🦀️.rs:197,251`). Reopening counts edit ids and operation ids: an edit of n > 1 operations counts n + 1 (BIM's `live-base/history-id-check-1223.md`, "Walls behind this one"), so a document can be saved and then not opened. g1-m11's stage `atomic-gesture` states that it removes the limit; it is not compiled and not in live.

| Zones | Gesture | operations | ids while editing / reopened | history bytes | gestures until 8 192 ids (editing / reopening) | gestures until 8 MiB |
| --- | --- | --- | --- | --- | --- | --- |
| 50 | one field edit | 1 | 1 / 1 | 246 | 8 192 / 8 192 | 34 026 |
| 50 | drag one zone | 6 | 6 / 7 | 1 773 | 1 365 / 1 170 | 4 721 |
| 50 | drag all zones | 300 | 300 / 301 | 83 520 | 27 / 27 | 100 |
| 50 | multi-edit of all zones | 50 | 50 / 51 | 8 018 | 163 / 160 | 1 043 |
| 500 | one field edit | 1 | 1 / 1 | 246 | 8 192 / 8 192 | 33 489 |
| 500 | drag one zone | 6 | 6 / 7 | 1 773 | 1 365 / 1 170 | 4 646 |
| 500 | drag all zones | 3 000 | 3 000 / 3 001 | 837 121 | **2 / 2** | 9 |
| 500 | multi-edit of all zones | 500 | 500 / 501 | 79 621 | **16 / 16** | 103 |

- **A drag is one edit.** Pointer moves change only the window's transient state (`A/✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️model/🧵️gestures/🖱️session/🦀️.rs`, `Phase::Move => stay`); operations are made at release.
- Dragging writes one `replaceSurfaceVertices` per surface. A window with an authored polygon adds one (500 zones, one window each: 3 500 operations, still 2 drags). The generated windows have none. A real model with adjacencies can add disconnect, boundary and volume operations.
- **One annual run: 0 operations, 0 history bytes.** The run is read-only; its results stay in the tool run (`A/✏️editor/🖥️editor-impl/🦀️.rs:185`).
- **Import: 0 operations, 0 history bytes.** A file opens as a new document; only the pack counts (500 zones: 150 KB).
- Copy, array and storeys write about 14 operations per new zone (counted from `🧵️arrange-reduce`, not computed by the port): copying 500 zones once is about 7 000 operations.
- Weather import: 16 operations and about 76 KB (last section), so bytes stop it long before identities do (481 imports).

## Compact gestures: before and after (computed)

**Computed, not measured** (`python3 🐍️document-size-measure.py --bulk`; same framing assumptions as above; nothing compiled). "Before" is the operations the editor spells today (for gestures without a mounted command: what their unmounted reducer spells; row counts per zone: 14 for delete and copy, 10 for a bundle that replaces 5 loads, 7 per matched pair). "After" is one `apply-batch` (the same mutations by column) or one `apply-arrangement`. Neither is mounted; `apply-batch` needs its retained preparation first, so today's figures are the "before" columns.

| Zones | Gesture | ids before (edit / reopen) | history bytes before | ids after | history bytes after | operation bytes after |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | multi-edit one field | 1 / 1 | 246 | 1 | 246 | 63 |
| 1 | delete selected zones | 14 / 15 | 2 030 | 1 | 861 | 681 |
| 1 | library bundle (replace loads) | 10 / 11 | 2 419 | 1 | 1 839 | 1 652 |
| 1 | match zones | 0 | 0 | 0 | 0 | 0 |
| 1 | copy | 14 / 15 | 5 463 | 1 | 287 | 111 |
| 1 | array, 3 copies | 42 / 43 | 16 168 | 1 | 298 | 121 |
| 1 | storeys, 1 above | 14 / 15 | 5 466 | 1 | 282 | 103 |
| 1 | mirror in place | 6 / 7 | 1 769 | 1 | 316 | 137 |
| 1 | open a file (import) | 0 | 0 | 0 | 0 | 0 |
| 500 | multi-edit one field | 500 / 501 | 79 621 | 1 | 1 813 | 1 629 |
| 500 | delete selected zones | 7 000 / 7 001 | 972 118 | 1 | 28 342 | 28 160 |
| 500 | library bundle (replace loads) | 5 000 / 5 001 | 1 164 125 | 1 | 29 341 | 29 152 |
| 500 | match zones | 6 265 / 6 266 | 1 041 001 | 1 | 29 237 | 29 057 |
| 500 | copy | 7 000 / 7 001 | 2 690 116 | 1 | 1 786 | 1 609 |
| 500 | array, 3 copies | 21 000 / 21 001 | 8 091 119 | 1 | 1 797 | 1 619 |
| 500 | storeys, 1 above | 7 000 / 7 001 | 2 690 119 | 1 | 1 781 | 1 601 |
| 500 | mirror in place | 3 000 / 3 001 | 837 117 | 1 | 1 814 | 1 635 |
| 500 | open a file (import) | 0 | 0 | 0 | 0 | 0 |

- One operation may hold 258 048 B (`ARTIFACT_STORE_OPERATION_MAXIMUM_BYTES`); the largest above is 29 KB. `apply-batch` must be grouped by kind to stay small (match-zones in authoring order is about 385 KB).
- The arrange planner adds at most 200 zones per step (`MAXIMUM_NEW_ZONES`), so the 500-zone copy, array and storeys rows are refused today and show the size only.
- Import writes no history: a file opens as a new document. Weather import (16 operations) can be one `apply-batch`; its bytes do not change.
- The store has no atomic multi-mutation that costs one identity: every operation of an edit takes one (`…/🌱️original-seeds/🦀️.rs:33`); the staged `atomic-gesture` removes the 8 192 limit but still sends n operations and is not live. Undo stores no inverse (`…history-messages-and-persisted-validation/🦀️.rs:385`), so inverse size costs nothing on disk.

## Each path

| Path | Limit and behaviour above it | Refusal before data loss? | Source |
| --- | --- | --- | --- |
| Create (new, example) | genesis of the empty model ≤ 65 536 B; examples are about 3 KB and arrive as `LoadDocument` | not reachable | `A/🌱️initialization/🦀️.rs:32`, `A/✏️editor/🧮️reduce-and-helpers/🦀️.rs:71-76` |
| Open File, converted model | file ≤ 64 MiB; result above 8 MiB or a member above 256 KiB: dialog "Too large to save", view read-only or cancel | yes | `R/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx:805-818` |
| Open a document archive file | same two limits, "“file” was not opened." | yes | same, `:227-228` |
| Autosave, open document | above a limit nothing is written, status unsaved, error notice | after the edit is applied, before the old file is overwritten | `R/🏛️ShellHost/🗄️shell-uri-documents/🔸️open-document/🟦️.ts:67-76` |
| Keep a converted or new document | "“file” was not saved; what was saved before is unchanged." | yes | `…/🔶️scope/🟦️.tsx:326-328`, `R/🏛️ShellHost/🛂️directory-route/🔶️catalog/🟦️.ts:57-60` |
| Export document archive | "Not exported, because the file could not be opened again." | yes | `…/🔶️scope/🟦️.tsx:160-171` |
| Export in a file format (JSON, epJSON, IDF) | no document limit | not needed | `A/✏️editor/🔀️file-transfer/🦀️.rs` |
| Store worker, folder write | only 80 MiB, throws | relies on the shell's check | `F/🏪️store/👷️worker/📁️folder/✍️write/🟦️.ts:37` |
| Guest load (reopen) | member above 256 KiB: `plugin.document-load.member-too-large`; parent and total above 80 MiB: `…too-large` | the document is already saved | `F/🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs:678` |
| Guest save | no size check | no | `F/🏪️store/🚪️io/📝️text/📦️document-spr-pack-and-history-composition/🦀️.rs:122-150` |
| Hub sync | 64 MiB per batch and checkpoint; no 8 MiB or member gate on outgoing edits | no | rows above, `F/🏪️store/👷️worker/🧊️cold-pair/🟦️.ts:13,58` |

The native shell, MCP and CLI save paths were not read.

## BIM

BIM does not get past the limits either. Its `ModelSnapshot` declares no owned member that I found, so it is a parent pair like the Energy model and has the same 8 388 576 B; 256 KiB does not apply to it. It only accepts a larger source file (IFC up to 96 MiB, `✏️s/🔌️plugins/🏙️bim/…/🚪️io/📄️natural-file/🦀️.rs:16`); a converted result above 8 MiB takes the same read-only dialog. The framework offers no per-artifact override.

## Imported weather

| Stored as | added to the pack (deflated) | against the limits |
| --- | --- | --- |
| EPW text inside the model (1 611 228 B) | 385 KB | fits 8 MiB; about 1.6 MB of history per import if the text is in the operation, so about 5 imports |
| typed hourly records inside the model | 315 KB | about 3 MB of history per import |
| columnar, deflated block (75 136 B, energy-editor's codec) in a member | 75 KB per import | 3 imports fit 256 KiB, a 4th does not (no inverse is stored, see above) |

Correction to the section below: its figures assume a persisted inverse and no save-side check. By `…history-messages-and-persisted-validation/🦀️.rs:385` the inverse is not written (so about 76, 152, 228, 304 KB after 1 to 4 imports), and the React shell does check members before saving (`…/📏️document-size/🟦️.ts:19-23`). The guest save and the hub path do not check, as that section says. Its 200 KiB guard stays on the safe side.

## Smallest correct fix

1. Large models: **change no constant.** They open within 8 MiB. Prove it with `acceptance/scenarios/06-large-model.ts` (1 000 zones: deflated pack above 256 KiB).
2. Weather: store the columnar block in the parent document rather than in one member. Then only the 8 MiB applies (about 100 imports of 75 KB), no `envelope_bytes` seam and no member guard are needed. Not verified: that the native parent mutation path carries a 75 KB value. If weather stays in members, one member per column (largest 9 787 B) gives about 26 imports with no framework change.
3. Keep `structure` and `zones` out of the members: a member holding the whole model would hit 256 KiB at a few hundred zones. Today the native projection is empty (`A/✏️editor/🖥️editor-impl/🦀️.rs`, test `native_child_restore_projection_is_empty`) and `energy_genesis_child_pack` (`A/🧬️schema/📸️snapshot/🧊️reference/🦀️.rs:348`) has no caller that I found. The weather-member plan relies on that derivation "like structure and zones", so check it before mounting.
4. Framework, separate work: refuse the oversized publication in the store itself (parent 8 MiB, member 256 KiB, EN and DE) so guest, hub, MCP and concurrent writers are covered; compact or fold history so a full document can continue; lift the 8 192 identity limit (`atomic-gesture`).


## Against BIM's guard

Checked against `GET-BIM-PLUGIN-WORKING-END-TO-END/1223e/0a`–`0e` and its `large-documents-1223.md` (design only). Patch line numbers are of the patch files. On 2026-12-23 live already holds the shell guard of `0b`/`0d` and `DocumentExtent`, not the hub batches of `0a`.

| Wanted | In the patches | Verdict |
| --- | --- | --- |
| (a) warn from 75 % showing size and what helps | `0b:280-281` 75 % in steps of 5, `0b:298-299` text, `0d:234` call | partly: percent and help, **no size** |
| (b) refuse new edits before an unsavable state | `0b:394-395`, `0b:470`, `0b:489-496` the extent is given to file actions only; `0d:156`, `0d:186-191` read-only view of a converted file | **missing for ordinary edits** |
| (c) never lose edits on close without saying so | `0b:315-317` status stays unsaved, `0b:335` text, `0b:164` retirement refused | covered in the React shell (the live close guard and page-unload guard read that status) |
| (d) guest save has a size check | `0b:489-496` measures for file actions only | **missing** |
| (e) hub outgoing edits have a size check | `0a:193-196` batch payload bound, `0a:25` takes back an edit the queue cannot hold; `0d:235` returns after the edit already left | **missing** (no document bound) |

Missing:
1. The 8 192 operation-identity limit: no warning, no guard and no size shown for it, in any patch. It needs both counts (editing: operations plus undo and redo; reopening: edit ids plus operation ids), and it stops a 500-zone model at the third drag of the whole building.
2. A refusal before an ordinary edit or gesture is recorded, for bytes and identities, in the store, so that the guest, the hub path, the native shell, MCP and CLI are covered.
3. The hub path: an edit that takes the document past 8 MiB (or the identity limit) is still sent to peers.
4. The warning names no size, no limit and no remaining room; a gesture can jump from below 75 % to above 100 % (one drag of 500 zones is 10 % of the limit).
5. Nothing warns as a member nears 256 KiB; only the refusal at the limit exists (`0d:364`).
6. The native shell has no warning (only its kept-file read limit changes).
7. The domain-neutral export refusal names "IFC" as its example (`0d:406`).

## Imported weather in the model document (energy-weather)

Read from source; nothing compiled or run. The earlier section of this place (weather in an owned member) is superseded, and two of its claims were wrong: the writer stores no inverse (`history_edit_from_edit`, `inverse: Vec::new()`), and the React shell does refuse an oversized member before saving (`archiveExcessV1`, `SAVED_MEMBER_MAXIMUM_BYTES_V1`). A third claim, in the mount plan, was also wrong: the native `EnergyModelSnapshot` declares no `structure` or `zones` child (`native_child_restore_projection_is_empty` in editor and viewer, no `genesis_child_pack` override, `energy_genesis_child_pack` has no caller), so nothing derives such a member.

- One import is one edit of 16 operations, about 76 KB of history; the first import also adds about 76 KB of content. After n imports the document grows by about (n + 1) × 76 KB.
- Energy refuses above an estimated 6 MiB. The history size is not readable from the guest, so it is estimated from the history rows; the shell's 8 388 576 B check is the backstop. The hub path has neither.
- Two concurrent imports each pass the guard and add under 0.2 MiB together: inside the margin. The later edit in HLC order wins as a whole, because every import writes all columns.
