# Native (wgpu) shell vs React twin: effects, file imports, refresh, inventory

Read-only audit. No repo source edited, no builds, no cargo. Only `git apply --check` (forward and `-R`) was run.

## Abbreviations

- `R` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine` (under repo root).
- `S` = `R/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging` (native shell staging, the live shell code).
- `PB` = `R/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu`.
- `FW` = `🧰️framework` (repo root).
- `T` = the GET-BIM-PLUGIN-WORKING-END-TO-END ticket folder.
- Line numbers are from `grep -n` / `sed -n` on the live tree at audit time (2026-12-22).
- "Read" = I read the code. "Inferred" = my reasoning from code, not traced or run.

## Status summary

| # | Item | Status | Key evidence |
|---|---|---|---|
| 1 | `Effect::OpenWindow` | partly (live arm, differs from TS) | `S/🪝️window-actions/⚙️settings-and-dock-persistence/🦀️.rs:308` |
| 2 | File imports (picker, pages, window, progress, cancel, notice) | partly; native has no receipt-notice reader, no 16-page window | `S/📂️doc-open/🎨️theme-file-import-and-accessibility/🦀️.rs:60,140,244,259`; `PB/🎞️original-media/📂️natural-source.rs:25,107` |
| 3 | Refresh of panels on full refresh | missing in native (TS fixed) | `S/🪝️window-actions/🧩️session-and-topology/🦀️.rs:223-232`; `FW/🔨️modules/🎠️kernel/🖼️ui/🦀️.rs:79` |
| 4 | Keep last picture while a body refresh is pending | partly | `…/session-and-topology/🦀️.rs:173,198,230,252`; `…/deferred-menus/🦀️.rs:309` |
| 5 | Patch inventory | see section 5 | `T/*1222*.patch` (21 files) |

Contract text in `T/open-window-1222.md`, `T/hosted-file-actions-1222.md` and `T/ifc-large-files-host-1222.md` is partly stale. Corrections are inline below.

## Correction list (contract text vs live tree)

- `open-window-1222.patch` is already applied. `git apply --check -R` exits 0; forward `git apply --check` exits 1. The contract says "not applied".
- The wgpu arm for `OpenWindow` is live at `S/🪝️window-actions/⚙️settings-and-dock-persistence/🦀️.rs:308`. The contract says wgpu "drops" it.
- `hosted-file-actions-1222.patch`: the `natural-source-gate.rs` hunk and the `mounted-owner/🦀️.rs` hunk are live. Only `mounted-owner/🧪️tests/🦀️.rs` still applies. The contract says "not applied".
- `ifc-large-files-1222.patch`: the framework `📥️natural-source.rs` ingress hunk is live, and so are its three wgpu hunks. The contract says the Rust side "does not exist" for the `action` field. It does exist: `FW/🔨️modules/📡️replication/📡️wire/🎮️command/📥️ingress/📥️natural-source.rs:51` (`NaturalSourcePrepare.action: Option<NaturalSourceWireAction>`).
- `ack-fault-1222.patch`: the `notice: Option<Vec<u8>>` field on `NaturalSourceWireAck` is live (same file, line 95). The patch as a whole conflicts in three other files.

## 1. `Effect::OpenWindow`

### Native today (exists, partly)

- Arm: `S/🪝️window-actions/⚙️settings-and-dock-persistence/🦀️.rs:308` (`semio_framework::kernel::Effect::OpenWindow { kind, params, .. }`). Verified live by reverse apply of `open-window-1222.patch`.
- Behaviour, read from code:
  1. Pushes `focusWindow` (`FOCUS_WINDOW_ACTION_ID`, controller `"framework"`) with `windowKindId = kind` and optional `fallbackWindowKindId` onto `settle.deferred_actions` (about L315).
  2. If `params.action` is set, builds the seed args from `params.args`, removes any `windowId`/`windowKindId`, and pushes `windowKindId = kind.0` (the requested kind, not the stand-in). Seed is pushed as owned when `action_owner` is set (about L316-322).
- Focus handler: `S/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🪟️layouts/🦀️.rs:21` `framework_focus_window`. Opens or raises through `S/⚓️dock/⌨️keyboard-and-palette/🦀️.rs:211` `focus_window_of_kind`.
- `focus_window_of_kind` raises `active_window_id` if it is mounted, else the first mounted window of that kind (L219-221). Otherwise it splits right (`split_root_with_window`, `DockSide::Right`, L226-232), then calls `persist_dock_layout`, `commit_window_topology_publication`, and announces `window.focus.opened` / `window.focus.raised`.
- No `shell.windowSplit` journal entry. grep for `noteShellCommand` / `windowSplit` in `S/⚓️dock/⌨️keyboard-and-palette/🦀️.rs` finds none. The journal entry point is in `S/🪝️window-actions/🧰️window-actions-and-commands/🦀️.rs` (also mentions `shell.windowSplit`).
- The catch-all `effect dropped tag=...` at `S/🪝️window-actions/⚙️settings-and-dock-persistence/🦀️.rs:330` no longer matches `OpenWindow`.
- No native Rust test exercises `OpenWindow`. grep for `OpenWindow|openWindow|open-window` in R `*.rs` returns only the arm, `🧱️elements/🐚️Shell/🧪️tests/🛰️wgpu-dock-close-reopen-journals/🦀️.rs` (text match on `reopenWindow` only), and a dock layout file.

### React reference (exists)

- Dispatch: `R/🧱️elements/🏛️ShellHost/⚡️host-effects/🟦️.ts:146-147` (`if ("openWindow" in effect)` → `applyOpenWindowEffect`).
- Effect: `R/🧱️elements/🏛️ShellHost/⚡️host-effects/🪟️open-window-effect/🟦️.ts` (47 lines). It resolves `openWindowRequestV1(kind, params)`, calls `applyFocusWindowV1` (open or raise, stand-in aware), notes `shell.windowSplit` on `opened` (line 34, with `windowKindId` and `instanceId`), then dispatches the seed through `applyDispatchActionEffect` with `openWindowSeedArgsV1(args, focused.guestWindowId, focused.windowKindId)`.

### Differences (read from code)

| Aspect | React | Native |
|---|---|---|
| Seed target | `windowId` = resolved guest window (`focused.guestWindowId`) | no `windowId`; the seed is queued behind focus and routed by the shell (inferred: to the active window; not traced) |
| `windowKindId` on seed | the resolved kind (stand-in when used) | the requested kind (`kind.0`, about L318) |
| Journal | `noteShellCommand("shell.windowSplit", …)` on a new window | none on the split path |
| Stand-in kind | `applyFocusWindowV1` resolves it, seed uses it | `framework_focus_window` resolves it; the seed does not carry it |
| Seed order | synchronous, after focus | seed is a second deferred action after focus (FIFO order holds; the window is not resolved at effect time) |

### What closing the gaps takes

1. Resolve the target window in the focus step: `framework_focus_window` (`…/🪟️layouts/🦀️.rs:21`) should return the `WindowKindFocus` window id and resolved kind to its caller.
2. Carry the seed into that step (or a new deferred op), and build the seed with `windowId` and the resolved `windowKindId`. This replaces the arm's two pushes at `…/⚙️settings-and-dock-persistence/🦀️.rs:315-322`.
3. Journal the new split: call the same `shell.windowSplit` path used for a hand-opened window (see `…/🧰️window-actions-and-commands/🦀️.rs`), when `focus_window_of_kind` returns `Opened`.
4. Smallest file set: `S/🪝️window-actions/⚙️settings-and-dock-persistence/🦀️.rs`, `S/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🪟️layouts/🦀️.rs`, `S/⚓️dock/⌨️keyboard-and-palette/🦀️.rs` (return value only), plus the journal call site.

### Test fixture and wiring

- TS fixture (exists): `R/🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/🪟️open-window/🔣️.json`.
  - Shape: `{ description, windowKinds: [ids], cases: [{ name, open: [ids], extra: [{id, windowKindId}], active, effects: [{kind, params}], expected: { windows, active, noted, notices, dispatched: [{action, args}] } }], invalidParams: [...] }`. Six cases, covering open, raise, hand-opened kind, null params, two requests in one batch, and an undeclared kind.
- Rust include (proposed): from `R/🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-shell-chrome-parity/🪟️open-window/🦀️.rs`, use `include_str!("../../../../🏛️ShellHost/🧪️tests/🧫️fixtures/🪟️open-window/🔣️.json")`. The precedent is `S/📂️doc-open/…/🦀️.rs:33`, which includes a TS fixture cross-tree.
- Existing native pattern: `R/🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-shell-chrome-parity/🎯️focus-window-of-kind/🦀️.rs` (fixture dir `R/🧱️elements/🐚️Shell/🧪️tests/🧫️fixtures/🎯️focus-window-of-kind/`).
- Mod wiring: crate `semio-renderer-wgpu-shell-tests-chrome-3` (`R/🎯️targets/🧊️wgpu/🌅️shell-tests-chrome-3/📦️packages/🦀️rust/Cargo.toml`). Its `🦀️.rs:34-35` has `#[path = "…/🔬️wgpu-shell-chrome-parity/🦀️.rs"] mod shell_chrome_parity_tests;`. The chrome-parity root (`…/🔬️wgpu-shell-chrome-parity/🦀️.rs`) mounts each feature folder as a submodule. A new `🪟️open-window/` folder needs one `mod` line there.
- Not run: no `cargo test`, no browser check.

## 2. File imports

### 2a. File-taking actions (`RequestFileOpen` with `fileAccept`, `fileMediaType`, `fileMaximumBytes`)

- Arm: `S/🪝️window-actions/⚙️settings-and-dock-persistence/🦀️.rs:282` (`Effect::RequestFileOpen { accept, read_as, import_action, args, multiple, max_file_bytes, … }`). Native (non-wasm): tries `queue_original_media` first (`…/🎞️original-picker.rs:25`), otherwise `request_file_open_answer` on the shell I/O lane.
- Picker, native: `S/📂️doc-open/🎨️theme-file-import-and-accessibility/🦀️.rs:259` `request_file_open_answer` (extensions from `accept`, native dialog, then `read_picked_file` at L244).
- `read_picked_file` (L244-257): checks the size limit before the read, refuses with `import-size-limit`, otherwise reads the whole file into a `Vec`. Unreadable files give `import-failed`.
- Picker, wasm: `request_file_open_answer` L294 posts a `request-file-open` JSON to the page door. The answer is parsed by `parse_file_open_answer` (L308-330).
- So the native import reads whole files into memory and then chunks them. It does not stream them.

### 2b. Page size

- Import chunks (native and TS payload imports): `IMPORT_CHUNK_BYTES = GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES / 2` (`FW/🔨️modules/🎠️kernel/🎞️media-jobs/🦀️.rs:578`), and `GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES = 65_536` (`FW/🔨️modules/⏱️trace/🧮️memory/🦀️.rs:55`). So a chunk is 32 KiB. `import_payload_chunks` is at `…/media-jobs/🦀️.rs:605`.
- Natural-source command pages (native): `COMMAND_PAGE_MAXIMUM_BYTES = 4_096` (`FW/🔨️modules/📡️replication/📡️wire/🎮️command/📥️ingress/🦀️.rs:6`). `COMMAND_MAXIMUM_PAGES` is the ceiling divided by 4 KiB (line 26). The ceiling is `GUEST_HOST_ANSWER_CEILING_BYTES = 8_388_608` (`…/⏱️trace/🧮️memory/🦀️.rs:67`).
- React natural-source pages: `NATURAL_SOURCE_PAGE_BYTES = 65_536`, `NATURAL_SOURCE_PAGES_PER_TURN = 16` (`R/🧱️elements/🔌️PluginRuntime/📚️natural-source/🟦️.ts:5-6`).
- So three page sizes exist: 32 KiB import chunks, 4 KiB native natural-source pages, 64 KiB React natural-source pages.

### 2c. Window of 16 pages with cumulative acks

- Native: none. `PB/🎞️original-media/📂️natural-source.rs` `stream` (L25) reads one 4 KiB page per crossing (loop L39-52; `count` at L45). `check_ack` (L107-130) requires `ack.page_index == index` (L110-112) and returns `natural-source.foreign-ack` otherwise. A cumulative `pageIndex = n` from a guest is therefore rejected.
- Caller: `PB/🌉️program-bridge-entry/🦀️.rs:446`. Used for PDF "Open File" (`natural_pdf_source()`, about L436).
- React: 16 pages per turn, cumulative receipt, at most one above what the guest last took (natural-source `🟦️.ts` header comment).
- Module path note: `R/🎯️targets/🧊️wgpu/🎞️media-transfer/🦀️.rs:1-6` mounts `natural_source` by `#[path]` to the ProgramBridge file. There is no `🎞️media-transfer/natural_source` folder; the requested path does not exist, but the module resolves through `#[path]`.

### 2d. Progress and cancel

- Native import: `ImportTransfer` (`S/…/🎨️theme-file-import-and-accessibility/🦀️.rs`, struct near L108) with `delivered` and `total` counted in chunks. Progress is chunks, not bytes.
- Drain: `S/🖐️pointer/🎨️theme-file-import-and-accessibility/🦀️.rs:10` `step_import_transfers` dispatches chunks in a loop until `IMPORT_TRANSFER_TURN_MS`. A chunk error ends that import with an `import-failed` notice (L22-27).
- Cancel: `S/🚶️session/🎨️theme-file-import-and-accessibility/🦀️.rs:76` `cancel_import_transfer`. Drops remaining chunks. If `delivered > 0` and the app declares `importAbort`, it queues that action. Shows `import-cancelled`.
- Native natural-source stream: has a `progress(offset, extent)` callback (`stream` parameter) and a `current()` cancel check. On cancel it sends a `Cancel` crossing (L58-68). `progress` is not visible in the Task Manager for native (not traced).

### 2e. Refusal notice

- Native does NOT read the receipt's `notice`. grep for `.notice` in the wgpu and ProgramBridge trees finds only the local `refusal.notice` string (`…/🎨️theme-file-import-and-accessibility/🦀️.rs:330`).
- Native natural-source acks: `Receipt::Refused` becomes `Err("natural-source.refused")` (`PB/…/📂️natural-source.rs` `cross`, around L100). The notice is dropped.
- Native words refusals from its own table `import_transfer_notice` (`…/🦀️.rs:75-88`, EN/DE hardcoded, codes `import-size-limit`, `import-failed`, `import-cancelled`). It does not use the fault-notice tables.
- Framework fault-notice machinery exists: `FW/🔨️modules/🎠️kernel/📜️history/🦀️.rs:571` `fault_notice` (used by `S/🎛️prefs/🗨️chrome-overlays-and-tour/🦀️.rs:34`). Native import does not call it.
- React: `settledFaultNoticeV1` (`R/🧱️elements/🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx`) is used in `⚡️host-effects/📥️document-load-effects/🟦️.ts`, `📡️operation-subscriptions/🟦️.ts:147`, and `📤️document-transfer-tabs/🔶️scope/🟦️.tsx:607`.
- `T/ack-fault-1222.patch`: the receipt `notice` field (struct, live at `…/📥️ingress/📥️natural-source.rs:95`) is in place. The patch still conflicts in `FW/…/🎠️kernel/🏷️notice-labels/🟦️.ts`, `FW/…/🎠️kernel/📜️history/🦀️.rs`, and `…/🧫️framework-notices/🔣️.json`. So a native reader is blocked until those hunks land.
- Smallest set for a native notice reader: `PB/🎞️original-media/📂️natural-source.rs` (`check_ack` returns the notice with the refusal) plus `S/…/🎨️theme-file-import-and-accessibility/🦀️.rs` (`import_transfer_notice` replaced by `fault_notice` lookup). Blocked on the ack-fault conflicts.

### 2f. Hosted and mounted paths

- `T/hosted-file-actions-1222.patch` instance-0 gate (`natural-source-gate.rs`) is live. The mounted-owner test hunk still applies.
- Native hosted file action is not wired (no native hosted document route found; inferred).

## 3. Refresh of panels on a full refresh

- Status: MISSING in native. The TS side was fixed.
- Native loop: `S/🪝️window-actions/🧩️session-and-topology/🦀️.rs:223-232`. Iterates every leaf from `flatten_panel_tab_leaves(&session.app.panel_tabs)` (L~210). Each leaf is gated only by `scope.wants_panel_body(&body_key)` (L227).
- `wants_panel_body`: `FW/🔨️modules/🎠️kernel/🖼️ui/🦀️.rs:79-85` returns `true` for `UiDirtyScope::Full`, `false` for `None`, and `panel_bodies.contains` for `Partial`. There is no visibility or open-tab check.
- Result: on every `Full` scope the native shell asks the guest for every declared panel body, including closed tabs. The contract's figure is 10 BIM panel bodies; the count is an app declaration, not counted here.
- `UiDirtyScope::Full` appears in about 50 call sites under the wgpu target (`grep -c`; includes wiring and tests). Examples: `…/📨️command-dispatch/🦀️.rs:62,81`, `…/📎️local-folders/🦀️.rs:117`.
- TS fix (live): `R/🧱️elements/🏛️ShellHost/🔁️contributions-refresh/🟦️.ts` (`holdHiddenPanelsV1` imported at L50; comment at L240 "Hidden panels a pass did not ask for"). Shell skips hidden tabs and fetches them when shown. The tool-run panel is always read (TS special case; the native loop also special-cases `FRAMEWORK_PANEL_TAB_TOOL_RUN_ID` around L240).
- Smallest native change: in the panel loop, skip a tab when it is not visible, record it as held, and fetch it on show. Needs the visible-tab set from the dock (not traced here). Files: `S/🪝️window-actions/🧩️session-and-topology/🦀️.rs` and a visibility source in `S/⚓️dock/…`.
- TS test (live): `R/🧱️elements/🛠️ShellHelpers/🧪️tests/🧫️fixtures/🙈️hidden-panel-fetch.json` (per contract; not re-read here).
- Native fixture or test for this: none found (not searched beyond the wgpu tree).

## 4. Keeping the last picture while a body refresh is pending

- Detached path (the normal settle path): `S/🖐️pointer/⌨️keyboard-and-palette/🔁️deferred-menus/🦀️.rs:309` `advance_owed_refresh` hands guest reads to `render_refresh_detached` (`S/🖐️pointer/🧵️shell-async-runners/🦀️.rs:23`) and returns. The frame loop keeps building frames from the documents it already holds. The apply step (`refresh_ui_rendered`, `…/session-and-topology/🦀️.rs:138`) then swaps documents. The `advance_owed_refresh` doc comment says so (about L302-306). **Paints last picture.**
- Synchronous path (`refresh_ui` → `refresh_ui_rendered(scope, None)`, used by several non-pump call sites such as `…/📨️command-dispatch/🦀️.rs:62,81`): for each wanted window body it first removes the old document (`window_ui.remove` at L173), then awaits `render_with_document` (L~177), then inserts the new one (L198). Panels do the same (`panel_documents.remove` L230, insert L252). Inferred: the shell is `&mut` across the await, so no frame is painted mid-refresh. The window is frozen, not blank.
- Error path (not in a comment): a render failure pushes a fault (L199-200) and does not reinsert the removed document. The window or panel then has no picture until the next successful refresh. This differs from the contract's "keep the last picture". Inferred from L173/L198 and L230/L252.
- Paged scene (native World asset pages, `WORLD_ASSET_RESPONSE_PAGE_BYTES`): not traced. The contract asks about this; I did not follow it into the renderer.
- Smallest fix for the error path: reinsert the previous document on `Err` (keep `previous` until `Ok`), in both loops.

## 5. Patch inventory (21 files in `T/*1222*.patch`)

Method: `git apply --check` (forward) and `git apply --check -R` (reverse), per file section. Sections are split on `diff ` headers or on `--- a/` / `+++ b/` pairs for header-less patches. "IN-TREE" means reverse applies, so the section is already live. Full per-section list: `/private/tmp/claude-501/s/594583152100/scratchpad/perfile.tsv` (741 rows). Helper scripts: `…/scratchpad/perfile.py`, `…/scratchpad/patchfiles.py`.

| Patch | sections | in tree | forward applies | conflict | open framework .rs |
|---|---|---|---|---|---|
| ack-fault-1222.patch | 20 | 17 | 0 | 3 | 1 |
| commit-compute-1222.patch | 5 | 5 | 0 | 0 | 0 |
| context-pick-1222.patch | 12 | 11 | 0 | 1 | 0 |
| edit-text-1222.patch | 15 | 12 | 0 | 3 | 0 |
| file-action-job-test-1222.patch | 5 | 3 | 0 | 2 | 1 |
| file-actions-1222.patch | 23 | 14 | 0 | 9 | 8 |
| grouping-1222.patch | 188 | 160 | 2 | 26 | 0 |
| guidance-1222-rebased.patch | 3 | 3 | 0 | 0 | 0 |
| guidance-1222.patch | 3 | 3 | 0 | 0 | 0 |
| host-input-1222.patch | 11 | 7 | 0 | 4 | 4 |
| hosted-file-actions-1222.patch | 4 | 3 | 1 | 0 | 1 |
| hub-lock-1222.patch | 1 | 0 | 1 | 0 | 0 |
| ifc-large-files-1222.patch | 27 | 19 | 0 | 8 | 6 |
| mesh-resources-1222.patch | 7 | 5 | 0 | 2 | 2 |
| open-window-1222.patch | 1 | 1 | 0 | 0 | 0 |
| plan-ink-1222.patch | 29 | 15 | 0 | 14 | 4 |
| section-pick-1222.patch | 10 | 6 | 0 | 4 | 0 |
| shown-selection-1222.patch | 17 | 16 | 0 | 1 | 0 |
| sync-backlog-1222.patch | 15 | 0 | 10 | 5 | 9 |
| view-schema-1222.patch | 324 | 320 | 0 | 4 | 0 |
| view-schema-editor-1222.patch | 21 | 17 | 0 | 4 | 0 |

"open framework .rs" = `.rs` sections not in tree whose path is under `🧰️framework` or the renderer/plugin trees. The BIM plugin and repo-replica paths are counted in the table only.

### Patches that touch a 🧊️wgpu folder (path, section status)

- `open-window-1222.patch`: `S/…/⚙️settings-and-dock-persistence/🦀️.rs` IN-TREE.
- `ifc-large-files-1222.patch`: `PB/🌉️program-bridge-entry/🦀️.rs` IN-TREE; `R/🎯️targets/🧊️wgpu/🧊️renderer/📦️kernel-runtime/🧮️kernel-core/📥️original-media.rs` IN-TREE; `R/🎯️targets/🧊️wgpu/🎞️media-transfer/🧪️tests/🦀️.rs` IN-TREE.
- `plan-ink-1222.patch`: `R/🎯️targets/🧊️wgpu/🎨️scene-canvas2d/🦀️.rs` CONFLICT; `R/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🖼️scene-nodes-and-image-upload/🦀️.rs` CONFLICT; `…/🎞️Scenes/🎯️targets/🧊️wgpu/🗃️scene-state/✍️editor-ink-gumball-and-canvas-layer-wire/🦀️.rs` CONFLICT; `…/🗃️scene-state/🦀️.rs` IN-TREE; `…/🎞️Scenes/🎯️targets/🧊️wgpu/🦀️.rs` IN-TREE. Also a test folder `…/🎞️Scenes/🧪️tests/🔬️wgpu-raster-frame-cost/` matches on name only (not under a 🧊️wgpu folder).
- No other patch touches a 🧊️wgpu folder.

### Framework Rust files not yet in tree (stacking-relevant)

- `ack-fault-1222.patch`: `FW/🔨️modules/🎠️kernel/📜️history/🦀️.rs` (conflict).
- `file-action-job-test-1222.patch`: `R/🔌️plugin/🧪️tests/🧬️mutation-fixtures-surface/🫴️file-action-laws/🦀️.rs` (conflict).
- `file-actions-1222.patch` (8): `R/🔌️plugin/🦀️.rs`; `…/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/🦀️.rs`; `…/📜️declaration/👷️job/🧵️reserved-tool-job/🦀️.rs`; `…/📜️declaration/📥️natural-file/🦀️.rs`; `…/🧵️instance/🔌️plugin-app-impl/🎟️natural-publication/🦀️.rs`; `…/🧵️instance/📨️dispatch/📥️staging/🎟️producers/🦀️.rs`; `…/🧵️instance/🖼️render/📥️staging/🏷️reserved-jobs/🦀️.rs`; `…/⚛️reactor/🏃️runtime/🧰️ops/🎞️raw-media/📥️natural-source.rs` (all conflict).
- `hosted-file-actions-1222.patch`: `R/🔌️plugin/🏇️mounted-owner/🧪️tests/🦀️.rs` (applies).
- `ifc-large-files-1222.patch` (6, all conflict): `R/🔌️plugin/🦀️.rs`; `…/🧩️app/🗂️natural-file-and-media-artifacts/🦀️.rs`; `…/🎞️media/📥️original-media/📥️natural-source.rs`; `…/⚛️reactor/🏃️runtime/🧰️ops/🎞️raw-media/📥️natural-source.rs`; `…/📥️original-media/natural-source-test.rs`; `…/🗂️natural-file-and-media-artifacts/🧪️tests/🔬️streamed-decode/🦀️.rs`.
- `mesh-resources-1222.patch` (2, conflict): `R/🔌️plugin/🪟️window/🦀️.rs`; `…/🪟️window/🧪️tests/🚚️scene-resources/🦀️.rs`.
- `plan-ink-1222.patch` (4, conflict): `FW/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🧱️canvas2d-layers/🦀️.rs` plus the three wgpu files above.
- `host-input-1222.patch` (4, conflict): under `R/♾️infinite/🌍️world/` (cursors, interaction authority, plan-and-publish, pointer-gesture test). Not wgpu.
- `sync-backlog-1222.patch` (9): repo replica (`FW/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/…`). Not renderer; 10 sections apply, 5 conflict.

### Stacking rules implied by the table

- New native `OpenWindow` work goes into the arm at `S/…/⚙️settings-and-dock-persistence/🦀️.rs:308`. Nothing else in the tree is open for it.
- New native natural-source work (cumulative acks, page size, notice reader) must stack after the open `ifc-large-files` hunks (`…/📥️natural-source.rs`, `…/natural-source-test.rs`) and `ack-fault` (`…/📜️history/🦀️.rs`).
- New native import chunk work stacks on the live `file-action-job` and `ack-fault` hunks only through the shared `import_payload_chunks` (kernel media-jobs, `🎞️media-jobs/🦀️.rs:605`); that file is in tree.
- Live `view-schema` (320 of 324 sections) is not a native concern.

## Tests and where they are wired (for a new native test)

- Shell test root: `R/🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-shell-chrome-parity/🦀️.rs`, mounted from `R/🎯️targets/🧊️wgpu/🌅️shell-tests-chrome-3/🦀️.rs:34-35`, package `semio-renderer-wgpu-shell-tests-chrome-3`.
- Pattern to copy: `…/🔬️wgpu-shell-chrome-parity/🎯️focus-window-of-kind/🦀️.rs` (`include_str!` of a JSON law, `host_test_shell()` fixture, `ActionDescriptor` built with `action_args_json!`).
- Other shell test crates: `R/🎯️targets/🧊️wgpu/🌴️shell-tests-chrome-4`, `🥪️shell-tests-docs-2`, `🍯️shell-tests-input-2`, and others listed under `R/🎯️targets/🧊️wgpu/`.
- Not run: no `cargo test`, no `repo test-file`, no build.

## Not verified / limits

- No build, no test run, no browser.
- Native `OpenWindow` routing of the seed (active window) is inferred; not traced.
- Native paged-scene refresh and the Task Manager progress UI were not traced.
- `IN-TREE` per section is a reverse-apply check; a section can match trivially if identical content exists elsewhere. Not checked per hunk.
- Contract docs (`T/open-window-1222.md`, `T/hosted-file-actions-1222.md`, `T/ifc-large-files-host-1222.md`, `T/refresh-scope-1222.md`) were read; their stated status is partly stale (see correction list).
