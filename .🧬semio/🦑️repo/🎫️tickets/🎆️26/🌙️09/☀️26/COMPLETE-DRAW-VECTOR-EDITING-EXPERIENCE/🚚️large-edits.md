# 🚚️ Large edits on a shared drawing (2026-12-23)

Read from source; nothing built or run. Sizes are estimates, not measured: 350 bytes of envelope per operation, 40 bytes per layer id, 70 bytes per mutation id, 700 bytes per imported path layer.

## Corrections to what `limits` refuses

- **Inverses never travel.** `mutation_envelopes_from_edit_since` writes an empty inverse, and so does the original edit writer (`🧵️operation-wire/📤️edit`: "derived inverses never travel"). My earlier statement that deletes and booleans are refused because of their inverses was wrong. The charge of inverses is removed from the script.
- `limits` refuses, on a shared document, before the first write: one forward operation above 252 KiB, or all forward operations with 512 bytes each above 960 KiB. In practice: about 1 700 per-layer operations, a picture above about 65 000 pixels with inline samples, one list of more than about 6 000 ids.

## 1. Inverses

Nothing to change on the wire. Who reads an envelope's inverse: the receiver accepts an empty one (`edit_from_operation_envelope_cold`) and computes its own in replay (`rebased_inverse`); undo is a `Revert` that names mutation ids; the hub only counts its bytes. So another client of the same user, the hub, replay and a reload need none. The one reader of a sent inverse, the database engine's `undo`, has no caller outside tests.

Still large, but local: the inline and group dispatch result (`result_from_last_edit`, `📤️emit`) copies **all** inverses onto **every** mutation. For n layers that is n² bytes in memory. It has to carry them once or not at all before any 10 000-layer command takes that path; whether draw's selection commands take it is not checked.

## 2. One operation for many layers: written

`🧩️prepared-copies/apply-list-operations.py` adds `DeleteLayers`, `CreateLayers`, `SetLayersOpacity`, `ReplaceLayersFill`, `ReplaceLayersStroke`, `SetLayersVisible`, `SetLayersLocked` and `SetLayersBlendMode` as new leaves at the end of `DrawingMutation`; no existing event changes its bytes. They are new events under the recording rule, after phase B. A batch of its own (batch 0): after all of phase B and the shared rows, before schema batch 1; `check` says so on any earlier tree.

- **Paint lists change fields.** `ReplaceLayersFill` and `ReplaceLayersStroke` carry a paint and `fields`. Empty `fields` replaces the whole paint (or removes it). Otherwise each layer keeps its own paint (the default one where it has none) and takes only the named fields: `rgb` keeps the layer's alpha, `width`, `cap`, `join`, `dash`, `miterLimit`, `dashOffset`, `align`, `startArrow`, `endArrow`, and `enabled` (only gives a paint where there is none). So mixed widths, dashes and alphas are one operation. A pinch that scales strokes of different widths still writes one operation per distinct stroke.
- A missing id is skipped with `mutation.partial`; if all are gone the leaf changes nothing and warns `mutation.no-op`.
- Lists are cut below 250 KiB, the existing transforms too.
- **Single or list for one layer:** the single leaf stays. Publication preparation and the live scrub preview handle only single leaves; move both to lists before removing any single leaf.
- Not covered: duplicate has no list form, image import and ungroup/to-path are mostly not grouped, SVG import is unchanged (the command emits only effects), `.feature` files are not extended, the host applies a list in one turn (no cancel partway), a single layer above 250 KiB still exceeds the limit, a too deep creation refuses the whole operation, existing command tests expecting single leaves are not updated.
- **Without this, 10 000 layers cannot be shared:** one batch takes at most 8 192 operations.

## 3. The 8 MiB batch: written (set `wide`)

The one batch maximum becomes 8 MiB (Rust, TypeScript, wire contract, pending and retention bounds, fixtures), `🧭️edit-lane` is deleted, and no second lane exists. The script applies `wide` only when named; `limits` comes with it.

**Hub memory, by reading.**
- Relay ring: `broadcast` with 256 frames per document would hold up to 2 GiB; `wide` lowers it to 16, so at most 128 MiB per busy document. A slower socket lags and is rebootstrapped.
- Sending: every socket clones the frame it received (at most 8 MiB) and encodes its own copy; `wide` adds one 512 MiB budget for all encoded copies.
- Receiving: `wide` caps a socket message at 8 MiB + 64 KiB (before: the library default of 64 MiB).
- **Bound:** 128 MiB × busy documents + 8 MiB × sockets + 512 MiB + about 24 MiB per socket that is writing just then. 100 participants on one document: about 1.4 GiB in the worst case, when all frames are at the maximum. Removing the per-socket term needs shared frames (`Arc`) in the ring; not written.

**Browser actor channel.** `BACKBONE_CHANNEL_MAXIMUM_BYTES` is the pending maximum (1 MiB) and would refuse a large batch; `wide` raises it with the retention limits.

**Tests that fill a batch.** The database submit, WAL span and hub batch-limit laws read the constant and grow with it; whether another bound stops them at 8 MiB is only known by running them. Updated by `wide`: the backbone batch fixture, the reactor oracle, the binding fixture and the shared-edit fixture. Raster's `📏️image-storage` fixture says 262 144 bytes per message and is already out of step with the tree; its owner has to set it.

**wgpu web socket (48 KiB), plan, not written.** Split in the transport, never in the edit. The door gets two more shapes: a send in parts (`index`, `count`), which the page joins and writes as one socket message, and a poll that hands out a large received message in parts, which the Rust lane joins into paged bytes. The page queue bound (1 MiB, oldest dropped) rises to two batches. Hub and clients above the door see whole messages. Today a message above 48 KiB cannot be sent, and one above 64 KiB cannot be received into the guest.

## 4. One limit for every document: written (in `wide`)

- The charge applies to every document (W10).
- An archive made before this opens as before. Attaching it checks every batch first; if one is too large, nothing is announced, the backbone is detached again and the person gets `sync.edit-too-large` (W12, W13). No route from an archive is needed.

## 5. Undo of large edits (set `limits`, R1 and R2)

A `Revert` or `Reinstate` with more than 192 KiB of ids leaves as several transitions under one `edit_group`, so one batch. The fold already withdraws a whole edit when any of its operations is named, so the parts fold to the same history. Law at 8 192 ids. **Still open:** a checkpoint `Commit` also lists every operation id and is not split.

## 6. The n² copy

Draw's selection commands do not take it: they publish through the retained typed operation (`begin_apply_batch`), not `dispatch_emit` / `result_from_last_edit`. It is taken by agent view operations, resumed tasks and grouped dispatch, so an agent editing thousands of layers that way still pays n². Not changed.

## Targets

Wire sizes, estimated.

| Action, 10 000 layers or 4 000 paths | Without the list batch | With it | Fits 960 KiB | Fits 8 MiB |
|---|---|---|---|---|
| delete | 4 MB, 10 000 operations: impossible | 2 operations, 0.4 MB | yes | yes |
| move | 1 operation of 0.45 MB: too large | 2 operations, 0.45 MB | yes | yes |
| recolour | 4.3 MB: impossible | 2 operations, 0.4 MB | yes | yes |
| SVG or PDF import | 4.2 MB, 4 000 operations | about 12 operations, 2.8 MB | no | yes |
| undo or redo | cannot be sent | a few ids, else split | yes | yes |

## 7. Capacity bounds outside the list script (to apply together with `apply-shared`)

A delete of more than 4 096 layers is still refused. Exact edits, in draw's `✏️editor`:

| File | Old | New |
|---|---|---|
| `💾️store-preparation/🦀️.rs` | `pub const DRAWING_BOUNDED_WORK_ITEMS: usize = 4_096;` | `pub const DRAWING_BOUNDED_WORK_ITEMS: usize = 65_536;` |
| `🎮️commands/✂️delete-selection/🦀️.rs` | `if ids.len()>4096 \|\| point_ids.len()>4096 {` | `if ids.len()>65_536 \|\| point_ids.len()>65_536 {` |
| same file | `let mut remaining=4096usize;` | `let mut remaining=65_536usize;` |

The third bound counts every layer the walk visits, so today a drawing with more than 4 096 layers cannot delete at all with this command. 65 536 is the store's row maximum. These bounds guard work done in one turn; with the higher value one delete can be one long turn, not measured. A test that pins 4 096 has to follow.
