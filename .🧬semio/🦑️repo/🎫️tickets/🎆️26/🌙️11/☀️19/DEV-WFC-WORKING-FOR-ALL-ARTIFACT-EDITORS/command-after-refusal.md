# 🛟️ The command after a refused command (2026-12-25)

## Cause

The instance keeps one typed source (`P/🎮️command/🎟️typed/🦀️.rs`). A command arms it (`admit`, `produce_action`, `admit_wire`) and only `advance_receipt` or `close_step` empties it. A refusal is an `Err` from the route; the reactor contains every such failure (`semio_framework_job::contained_fault`) and keeps the instance alive. Where the route does not close the source first, the next `produce_action` finds another command's `action` and fails with `InvariantViolated`, which kills the guest.

- Release copy and `tree2`: no route closes the source.
- Live tree: `settle_refusal`/`refused_turn` existed on the action, command, response and intent routes, but only for a `Fault` or an `InvalidValue`.

## Wire limit

`plugin.command-wire-exceeds-maximum` is raised in `P/📜️declaration/👷️job/🎮️command/🧬️op-binary/🦀️.rs` (`MEASURE`), after the source is armed: the producer lives inside the source (`produce_action` -> `producer.advance`). Nothing on that path clears it; the route has to (`settle_refusal` -> `refused_turn` -> `close_step`).

## Paths after arming

| path | closed by | before this change |
|---|---|---|
| action (`dispatch_action`; also `handle_action`, `handle_action_invocation`, manifest action) | `settle_refusal` | only `Fault`/`InvalidValue` |
| command (`dispatch_command`, `handle_command`) | `settle_refusal` | same |
| response action, intent | `settle_refusal` | same |
| preview of a command or action (`dispatch_command_frame`) | `settle_refusal`, preview state closed once answered | nothing |
| value refusals `OwnershipLimit`, `WorkLimit`, `DepthLimit`, `UnsupportedOwner`, `AllocationFailed`, `Canceled` on any route | `contained_fault` is now the one criterion | passed through, source left armed |
| task resume | `TaskResumes::failed` -> `close_step` | already closed |
| window fact delivered inside an action | route closes the source; the refused fact is now dropped | fact stayed queued and refused every later command |
| background window fact (own source) | route marked completed, source closed by the next step | stayed armed and was retried for ever |
| clipboard preview, reserved actions, catalogue example, extension-claimed actions (tool-run verbs), document-loading/read-only/history refusals | never arm the source or refuse before it | - |

A second fault of the same kind by reading: `picker_custody` and `window_selection` were reset neither by `advance_receipt` nor by `close_step`, so the command after one with picker custody would hit `bind_picker_custody` with a different value (`InvariantViolated`). Both are now reset.

Not handled: a refused command that is abandoned (never re-driven) between two closing turns would leave its refusal for the next command. The reactor re-drives a pending command, so no such path is known.

## Commands of the five editors above 64 KiB (by reading)

Only wfc3d declares its own bound (`wfc3d_command_wire_maximum`: `ImportMediaFile`, `CommitFill` up to 540 672 bytes). The others use the default 65 536.

| editor | command | largest allowed size |
|---|---|---|
| grid2d | `ImportMediaFile` | file 393 216 bytes (measured: 108 940-byte file refused with 108 961 over 65 536) |
| grid2d | `CommitFill` (whole solve, not parted) | bounded by `MAX_GRID2D_OUTPUT_BYTES` 1 MiB of output |
| wfc2d | `ImportMediaFile` | file 262 144 bytes plus envelope |
| wfc2d | `CommitFill` | parts of `FILL_PART_BYTES` = 65 536 entry bytes plus head, so a full part is above 65 536 |
| grid3d | `ImportMediaFile` | file 262 144 bytes plus envelope |
| grid3d | `CommitFill` | cell text `PART_TEXT_LIMIT` 65 536 per part plus head, so a full part is above 65 536 |
| bitmap | `ImportMediaFile` | `BITMAP_FILE_PAYLOAD_BYTES`, about 5.6 MB |
| bitmap | `CommitFillSolve` | parted; `PART_BYTES` = 65 536 plus head |
| bitmap | `KeepPreview` with `pixels` | base64 of up to 65 536 pixels, about 87 KB |
| wfc2d, wfc3d | `PinSlots`, `RestrictSlots`, `ReleaseSlots`, `KeepPreview`, `CollapseSelectedSlots`, `Select*` with `ids` | UI lists hold at most 256 ids (above 64 KiB only for ids over about 250 bytes); a direct caller exceeds it with about 10 000 short ids (ids up to 1 024 bytes, 65 536 slots) |
| grid3d, bitmap | cell lists | the UI sends the selection implicitly; only a direct caller can exceed it |

The sizes of `CommitFill`, `CommitFillSolve` and `KeepPreview` are not reproduced by a run.

## Browser reproduction (release core, grid2d)

Imported a 108 940-byte board through the file input inside the page: refused. Next command (Import Grid again): "original-turn.native-return-refused: semantic: InvariantViolated: typed producer changed its original action storage or factory", "guest of actor wfc#1 is dead".

## Files for the release copy (`serve2`, byte-equal to `tree2` before this change)

`P/🎮️command/🎟️typed/🦀️.rs`, `P/🧵️instance/🔌️plugin-app-impl/🦀️.rs`, `P/🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs`, `P/🧵️instance/📨️dispatch/📥️staging/📣️host-events/🦀️.rs`, `.../📣️host-events/background.rs`. Port the hunks, the live files carry other changes (the `tree2` versions are the port).

## Command wire of the four other editors (corrected after the table above)

Each editor declares its bound like wfc3d (`*_command_wire_maximum`, `original_action_command_producer`):

| editor | `ImportMediaFile` | finished solve |
|---|---|---|
| wfc2d | `WFC_2D_FILE_BYTES` + envelope | `CommitFill`: `WFC_2D_RETAINED_RAW_BYTES` |
| grid2d | `WFC_GRID2D_FILE_BYTES` + envelope | `CommitFill`: `GRID2D_RETAINED_RAW_BYTES` |
| grid3d | `GRID3D_FILE_BYTES` + envelope | `CommitFill`: `GRID3D_RETAINED_RAW_BYTES` |
| bitmap | `BITMAP_FILE_PAYLOAD_BYTES` + envelope | `CommitFillSolve`, `KeepPreview`: `BITMAP_RETAINED_RAW_BYTES` |

The envelope (`file_command_wire_bytes`, engine) is a 255-character name of four bytes each plus 64 bytes of field frames. `import_maximum_bytes` of wfc2d, grid2d and grid3d is now the picker's file limit, so a larger file is refused by the import staging (`file-import.size`, both languages) before any command is built.

Parts were not shrunk to fit 65 536 including their head: a part's head carries the tile id list and can alone exceed 65 536, so a part cannot be guaranteed to fit. The bound is the route's admitted raw bytes, as in wfc3d.

Any other oversize command is refused at `MEASURE` (after arming, harmless with the fix) and worded by a new framework notice for `plugin.command-wire-exceeds-maximum` (Rust table, TypeScript twin, fixture; the fixture also lacked `sync.edit-too-large`, added).

Each editor's unit tests got `the_largest_file_and_solve_fit_their_command_wire`. "The next command works" is the framework law `a_refused_command_leaves_the_next_command_of_every_route_working`.

## State of the tests

Nothing ran to completion. The red run (`semio-plugin-tests-11-2` in `tree2`) was ended after 37 minutes at 523 compiled units, before any test, when large cargo runs were ruled out. The framework fix is now ported to `tree2` too, so to see red the hunks have to be taken out first. No Rust edit is compiled; no `rustfmt` is installed for a syntax check.

## More files for the release copy

`✏️s/🔌️plugins/🀄️wfc/⚙️engine/🦀️.rs`; the editor files `◻️2d/…/✏️editor/🦀️.rs` and `🧭️dispatch-and-artifact-editor/🦀️.rs`, `🔲️grid2d/…/✏️editor/🦀️.rs`, `🧱️grid3d/…/✏️editor/🦀️.rs`, `🖼️bitmap/…/📝️artifact-editor/🦀️.rs`; `🧰️framework/🔨️modules/🎠️kernel/📜️history/🦀️.rs` and `🏷️notice-labels/🟦️.ts`.
