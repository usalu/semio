# l2n merge: renderer, shell, ui TypeScript (ae26c5eb8112e9deb)

Nothing compiled or run. No live source written. Resolved files are in `~/.l/l2n/resolved/`, live-wins lines with a reason each in `~/.l/l2n/live-wins-renderer.txt` (44).

## Conflict and two-way files (49): 18 resolved, 31 live wins, 0 unresolved

| Feature from l2n | Decision | Files |
|---|---|---|
| Static site: ask before replacing an unsaved document, confirm or report a failed open | port | command bar, core, shell host, document-transfer scope, backbone events, brand panel, command registry (hub command) |
| A cancelled pick frees its slot; "another import is still running" | port, combined with live's `idle`/`release` | selected-file operations and test, document-load effects, notices |
| Keyboard areas: shortcuts blocked by focus | port | document-transfer ref |
| Straight line (Shift+click and keys), pen pressure, no-layer overlay, target layer fallback, `press` argument | port into live's newer editing host (from `keyboard-lines`, `l2n-stroke-argument-press`, `no-pixel-layer-notice`, `paint-only-fallback`) | Paint2dHost editing |
| Zoom tool, auto-select while moving | port | Paint2dHost, transform overlay, scene document type |
| PointPlot host, extension press lane, data-URL icon size | port | ElementHosts, node tree |
| Chosen-tool reader | live wins (port-ui input registers) | mode windows, panel hosting, paint host |
| Restart after trap or worker loss | live wins (dead-actor router, guest recovery) | lifecycle, actor trap, runtime singletons, ChromePanels, footer, i18n |
| Person id across reloads | live wins (shell session) | identity ports, identity binding, directory route |
| Stall watcher, canvas fit, queued input, import band | already in live (port-ui) | operation settle, canvas fit |
| Longer program notices | live wins (reports and severity timing) | transient notice, shell model, host effects |
| Folder read-back hold; layers session; Space navigation; wgpu browser host; source offer | live is newer | |

## Checks

- `~/.l/l2n/link.py` over live overlaid with the clean, merged and resolved files: no import of a missing export introduced. What it still reports in source files exists on live without the merge (`view-signs` and `water/material` files missing, two wgpu frame-worker imports, `three-hooks` names it cannot parse).
- No live export disappears from any taken file.
- Unbacked removals: `panel-exclusivity` rewrites the Escape handler and keeps panel close (correct); view aids, display views, host contract are additive (`autoSelect`, `press`).

## Needs a compiler or another area

- `paint-stroke` must accept `press` and `ps` (Rust, raster list takes it clean). Live's Rust has `gesture`; if the raster side keeps live there, this TypeScript must too.
- `pickLayerAtScreenJson` must exist in the paint wasm session (auto-select).
- `shard-client` test `terminal-first-turn` calls `admitsAutomaticRestart`, which live wins removes; its owner should drop it.
- The React test config keeps live's suite list; new l2n suites (`static-site`, `keyboard-lines`, `raster-keyboard-journey`) are not registered.

## Added after the merge: File ▸ New asks too

- File ▸ New passes the same gate as open and import: `supersededForNewDocumentV1` in `🧊️static-site/🚧️supersede`, called in `document-transfer-tabs/🔶️scope`. Nothing is asked off the static site or when the document has no edits; a document switched while the question is open is not replaced.
- The dialog now returns focus to where it was, and takes Escape through the shell's Escape arbiter ahead of other surfaces.
- "Unsaved work" is the gate's existing meaning: the document has edits. Edits already exported to a file still count.
- Law: `🧊️static-site/🧪️tests/🙋️question` (7 cases, en and de), registered in the engine's React test config. **Not run.**
- `resolved/` overrides these `clean` files: the two supersede files and the test config.

Also redone on top of later live edits by a550e0532e97007b8: document load effects, paint editing, document-transfer scope, transfer notices.
