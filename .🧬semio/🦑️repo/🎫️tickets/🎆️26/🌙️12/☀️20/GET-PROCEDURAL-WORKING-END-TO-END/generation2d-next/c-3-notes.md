# 📄️ c-3: drawing scene pages (patch only)

`c-3-scene-pages.patch`, `patch -p1 -F0` at the root, on stack A + the `apply-b.sh` list. Apply after `c-1-refresh-scope` if both go in (both change `retained-commands`). Not added to any apply script.

**Nothing compiled or run.** Checked: applies with `-F0` on copies of live + list B; the edited Rust parses with `rustfmt`.

## Changes

| Topic | Before | After |
|---|---|---|
| parsing | all arrived nodes parsed on every render | each row parsed once, in the page that completes it (`DrawingSceneRead::parsed`) |
| in flight | 1 request per evaluation | up to 4 (`DRAWING_SCENE_PAGES_IN_FLIGHT`), pages of one drawing or several drawings, in handle order; out-of-order pages wait |
| page size | 8 KiB | asked as `bytes`: editor, viewer and export 60 KiB (one leaf ≤ 64 KiB with its envelope); flow app 8 KiB (16 384 B raw quota). The owner halves down to 8 KiB when the turn grant is smaller |
| offsets | cut at char boundaries | scene text is ASCII (`\uXXXX`), so any byte starts a page |
| owner cache | 1 scene | 4 scenes, so parallel drawings are not flattened again per page |
| old picture | blank, then partial | the output keeps its last whole picture, with the progress or refusal line (en+de) of the new drawing, until the new one is whole (`kept_drawing_layers`) |
| reader state | cloned per read | `Arc` |

Kept: retries, 5 s deadlines (now counted per request), supersede = cancel, refusal and omission lines, export wait registry.

## Counters and laws

`DrawingSceneRead::counters` (per drawing, so parallel tests do not interfere): `requested` (same events as `c0` host counter `scene.page.read`), `accepted`, `parsed_pages`, `parsed_nodes`.

- `each_page_is_parsed_once_and_an_unchanged_drawing_is_never_asked_for_again`: `accepted == parsed_pages == pages`, `parsed_nodes == rows`, window ≤ 4, doubled page asks nothing, **second read of an unchanged drawing: 0 pages**.
- `a_slot_keeps_its_picture_until_the_new_drawing_is_whole` (preview).
- Reply cases: new "out of order"; `asked` updated for "dropped reply" and "newer revision"; TypeScript model rewritten for the window.
- Draw receipt law: five drawings, so that one replaces the oldest of the four kept.

## Open

- 60 KiB replies were not checked against the real extension turn grant or the host's reply path.
- One emit can now carry 4 `readScene` calls and 4 delayed actions with the same request id: check web, wgpu and MCP hosts.
- If an evaluation drops an output while it recomputes (not checked), that output is still blank until the new handle appears.
- The kept picture is remembered per layer prefix and output path, so two documents in one component instance with equal widget ids could show each other's old picture while loading.
- Parsing is once per page; lowering parsed nodes to layers still runs on each render.
- A settled hop still asks again for unanswered pages (revives a read whose window closed).

## Run

`semio-os-flow-drawing`, `semio-os-flow-preview`, `semio-s-plugin-flow-draw`, generation2d preview-eval, editor, viewer, drawing-readback, mounted composition laws; `bun test` on `📨️scene-pages/🧪️tests`.

## Review (23 Dec, reading only; nothing compiled)

- **Page size is back to 8 KiB** for editor, viewer and export (`scene_read_invocation` asks `DRAWING_SCENE_PAGE_BYTES`); this replaces the 60 KiB row above. The grant side is safe (the pager halves) and the command quota is 8 MiB, but no one has run a 60 KiB leaf through the retained reply decode. Raise it only with that run. The 4-request window stays; the in-process read still uses the maximum.
- Read: signatures and callers of the changed functions, export refusal match, page order (early pages wait, short pages are re-filled), supersede forgets the old read.
- Still open: whether a host keys delayed actions by request id (then only one of 4 deadlines survives; a settled hop still re-asks).
