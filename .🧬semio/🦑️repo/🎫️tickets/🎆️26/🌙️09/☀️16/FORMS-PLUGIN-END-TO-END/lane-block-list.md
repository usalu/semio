# Lane block-list: host events and scene contract (Forms and playbook share it; every new field is optional)

## Windowed scenes (steps carry `blockCount`; without it nothing changes)
Row space: per step one header row, then `blockCount` rows. `steps` always holds all steps; `step.blocks` only the delivered contiguous slice, starting at `step.blockOffset`.
`scene.rowExtent` (CSS px for unseen rows, default 64), `scene.selectedCount` (all selected blocks), `scene.selectedIds` (only delivered block ids and selected step ids).
Rust: `BlockListStep.block_offset/block_count`, `BlockListScene.row_extent/selected_count` (all `Option<u32>`). Range: `block_list_window_slices(&block_counts, first, count) -> Vec<(offset, len)>`; before the first `showRows` use `0, BLOCK_LIST_WINDOW_ROWS` (60).
A windowed plugin also maps (view or selection state, ephemeral, window-local; no document edit): `showRows { first, count }`, `selectRange { fromId, toId }`, `selectAllBlocks {}`; `commands` must name `removeBlocks` and `moveBlocks`.
Selection beyond the delivered rows: `removeBlocks`, `duplicateBlocks`, `copyBlocks`, `cutBlocks` carry `{ selection: true }` instead of `blockIds`; `moveBlocks` carries `{ selection: true, direction: "up"|"down"|"previousStep"|"nextStep" }` or `{ selection: true, toStepId, afterBlockId? | beforeBlockId? }` (neither = start of step). Every `index` is the position in the whole step.

## Other scene additions
Scene `selectedIds`, `commands`; palette entry `group` (consecutive entries share a heading); block `required`, `badges [{ id, label, iconId? }]`, `preview { control, options?, placeholder? }`; all texts localized by the plugin.
`preview.control`: `line paragraph number choice choices menu toggle slider date time color file scale media signature grid`. The host presses `selectedIds` plus `selectedId`. Absent is `None`, never an empty list.

## Events
Always (unchanged): `addStep {}`, `removeStep {stepId}`, `moveStep {stepId,index}`, `addBlock {stepId,kind}`, `removeBlock {stepId,blockId}`, `moveBlock {blockId,fromStepId,toStepId,index}` (index = final position), `interactionSelect {domainId,targets (JSON string),merge: replace|invertive,method: pick}` (range and select-all send all targets with `replace`).
Only when `commands` names them, one undo step each: `renameBlock {stepId,blockId,title}`, `renameStep {stepId,title}`, `removeBlocks {blockIds}`, `moveBlocks {blockIds,toStepId,index}` (index counts the destination without the moved ones), `duplicateBlocks {blockIds}`, `duplicateStep {stepId}`, `copyBlocks {blockIds}`, `cutBlocks {blockIds}`, `pasteBlocks {stepId,index}`, `addBlockAt` (`addBlock` then also carries `index`). `blockIds` are in document order. Without the batch names the host sends one `removeBlock`/`moveBlock` per block.

## Done
React host (inline rename, multi-selection, keyboard focus and moves, duplicate/clipboard events, pointer and touch drag with insertion line and auto-scroll, step reorder, previews, required mark, badges, palette groups, empty states, windowing, live announcements, English and German), scene contract in Rust, TS, JSON Schema, proto, GraphQL and the typed catalog, wgpu painting of selection, required mark and badges.

## Ran
`ts-tests.sh`: `block-list-interaction` 19/19 (includes the law: same rows, events and DOM size for 1,000 and 100,000,000 blocks per step), `block-list-presentation` 8/8, scene `block-list` 3/3. `tsc` on the host and its tests: the one block-list error (an unknown icon name) is fixed afterwards and not re-checked; the other errors are outside this lane (i18n `previousEntries`, `restartPlugin`, `payloadUploading`, `map`).
`shell-holds` does not load (a module of `Canvas2dHost`/`ShellHost` is missing from other work); its block-list driver assertions passed in a temporary copy. Rust: written, not compiled as far as seen; no result of my `semio-ui-scene-views` test or Forms round yet. Vitest and a real browser did not run.

## Open
- Authoring lane: forms builder render fills none of `commands`, window fields, `required`, `badges`, `preview`, `group`, `selectedIds` (all `None`); args bridge does not map the new events.
- wgpu host: no inline rename, keyboard, multi-select gestures, previews or windowing; `scene-render` check not run.
- Playbook maps none of the optional commands; its builder behaves as before plus keyboard focus, multi-selection and drag.
- Browser check of drag, touch long-press, focus restore and scroll anchoring with measured row heights.
