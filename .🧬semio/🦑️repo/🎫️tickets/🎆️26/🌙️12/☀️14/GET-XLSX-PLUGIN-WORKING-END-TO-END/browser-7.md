# Browser stage 7: integration-7 as a complete React renderer (2026-12-22, about 20:15)

`Z/browser-7` (`tree/`, `stage.json`, `private-only.txt`). **Never land it**: the bases of private files are all zeros, so `repo land`
refuses them. Nothing in the live tree was written by hand or regenerated. No Cargo, no browser, no real build or serve.

## The live tree moves

Other machines published into the renderer all evening (hand relays included). The private set went 27 (report) → 18 → 2 → 8 within
an hour. **Re-solve right before building:** `zsh T/browser-7-tools/run.sh` (about 5 min). It recreates `Z/browser-7` from
`Z/integration-7`: for each unresolved edge it takes the newest version of one file that resolves (store journals and blobs, then
`HEAD`), puts our change on top where the file is ours, drops it again if live has become complete, poisons the bases, merges live
changes into the other stage files, renders the ui-contract mirror and walks. A file of ours whose merge conflicts needs a hand merge
in `Z/browser7-tools/hand/<path>` (four were needed at 19:10; none now, their live versions are complete).

## Private set now

Eight older files, none of them a file of ours (list with origin and hash in `Z/browser-7/private-only.txt`):
`World3dHost/🎯️marquee-and-bridges`, `World3dHost/🧭️fit-and-presence/🔸️meshes-ref`, `ShellHost/⚡️host-effects`,
`ShellHost/🪝️host-ports`, `🧑‍💻dev/🪝️host-ports`, `Canvas2dHost/🗂️layers-session`, `NodeGraph`, `NodeGraph/♿️outline`.

`⌨️gesture-keys` was placed from `found/` as instructed; its author's copy arrived in live at 19:13, so it is no longer private.

## Change to `Z/integration-7`

- `📌️ChromePanels/⌨️settings-keybindings` and `🛂️manifest/⌨️shortcuts/🧪️tests` use `YIELDING_SHELL_CONTROLS`; `yields` means
  `"bound"`, which is what `shell.json` lists (`ui.find.toggle` stays a real conflict for a plain app binding).
- Removed or renamed names of all stage TypeScript were checked against all live importers: only the two files above broke.
  `📊️table-window` lost three names with no live importer. Rust: a name search of removed `pub` items found no live user.
- Not rebased (the coordinator owns it). Live has moved under `📚️I18n`, `🌐️i18n/🧩️content-hosts`, `🔌️plugin/🦀️.rs`,
  `🗣️Interpreter/🧱️node-tree` (all merge cleanly) and **`🔌️plugin/📜️declaration/📋️clipboard/🦀️.rs` (conflict)**.

## `InputProps.completion`

`repo run @semio-tech/ui-contract-rs:generate` writes `🛂️manifest/🤖️generated/📜️ui-contract/🟦️.ts` (git-ignored) from the ui-contract
schema table. The stage overlay does not run it; it carries live's file of 12-21. `run.sh` renders the same function into
`browser-7/tree` (`render.ts`), so the overlay has it and live is untouched. After landing, live needs the command once.

## Import walk (values and types, browser entry points and stage tests, live plus browser-7)

2116 files. No unresolved relative or workspace source module. Twelve edges remain, **not zero**:

- 4 engine packages (`framework-editor-rs`, `framework-surface-rs`, `flow-core` ×2) and 2 wgpu assets: build outputs, absent in live too.
- 6 type names that live does not export (`DockSkeleton`, `DockTab`, `PersistedAnchor`, `DockState`, `SpawnedWorkspaceStoreV1`,
  `CapabilityText`). Erased at build.

The Vite config graph (4428 files) has none.

## Type check (`repo stage typecheck`, two runs, one rerun used)

Run 1 (19:30): 45 errors in 76 files. Run 2 (19:41): 52 errors in 64 staged files, plus 48 in files it does not count (not read).
**No error sits on a line we changed.** `completion` is gone.

| Errors | Where | Cause |
|---|---|---|
| 42 | `🪞️agent-shell-state` | live (as in review-7-framework) |
| 1 | wgpu `plugin-handle:27` | live |
| 6 | `document-transfer-ref` 66, 143, 144 | live file against live neighbours of others (gesture-key decision, file drop) |
| 1 | `layers-session:347` `secondaryPresses` | live |
| 2 | `layers-session` `editing` | from the older private file; types only |

Both logs: `Z/browser7-tools/typecheck-1.out`, `typecheck-2.out`. The last re-solve (8 private files) is **not type checked**.

## Boot from the stage (`xlsx-pane-boot.sh`)

New parameter `STAGE=<stage dir>` with the helper `xlsx-stage-overlay.ts`. It serves Vite from the stage overlay, refuses when the
overlay lacks any staged file, builds no component and requires both wasm paths. Passed with `DRY=1` and dummy wasm files only.

```
zsh T/browser-7-tools/run.sh
repo stage typecheck Z/browser-7          # brings the overlay up to date; type errors do not matter to the boot
STAGE=Z/browser-7 STDIO_WASM=<…> OFFICE_WASM=<…> zsh T/xlsx-pane-boot.sh
```

Needed from the Rust side, both `wasm32-wasip2`, prototype profile, from live plus integration-7 sources:

- `semio_hub_stdio_component.wasm` (`semio-hub-stdio-component`)
- `semio_hub_stdio_office_xlsx_prototype_component.wasm` (`semio-hub-stdio-office-xlsx-prototype-component`)

No descriptor file is needed: publish probes `describe()` of the component and writes it; the session step then requires the roster
of the three XLSX apps, editor and viewer. Support, publish, session and activate still run live tooling (no stage file touches it).

## Doubts

- Never bundled or run. The walk proves names exist, not that mixed versions behave; type errors above are real mismatches.
- The engine packages are absent in live. Whether the pane serves without them, or needs `ENGINES=1`, is not verified; engines built
  into live after the last overlay sync would not be in the overlay.
- A later `repo stage typecheck|test` resyncs the overlay with live and can reopen gaps; a running Vite then sees them.
- The older files drop others' recent work in the pane (3D host, node graph, host ports, canvas session).
- Shortcut catalogue test on the stage: 2 pass, 1 fail. The one difference is `ui.nav.up`, which `shell.json` marks as yielding and
  neither live's set nor ours has, so it is red on live too. Not ours; not changed.
