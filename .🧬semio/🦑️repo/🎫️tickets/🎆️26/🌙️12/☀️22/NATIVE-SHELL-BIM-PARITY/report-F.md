# Package F: OpenWindow, import refusals, natural source pages, hidden panels, last picture

Nothing was compiled or run. All names and signatures were checked by reading.

`C`, `R`, `S` as in `brief.md`. `ST` = `R/🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-shell-chrome-parity`.

## Integration requests (required, the code does not compile without 1 to 3)

1. `S/📄️docs/🧬️component/🦀️.rs`, in `DocumentState`, after `pub panel_documents: HashMap<String, UiDocumentLease>,`:
   ```rust
       /// 🙈️ App panel tabs a refresh skipped while hidden; each is fetched once shown.
       pub held_panels: std::collections::BTreeSet<String>,
   ```
2. `S/🐙️state/🧩️session-and-topology/🦀️.rs`, after `panel_documents: HashMap::new(),` (line 225):
   ```rust
                   held_panels: Default::default(),
   ```
3. `S/🔀️actions/🎬️shell-actions/🎯️dispatch-action/📂️open.rs`, line 24 (`start_native_open`):
   ```rust
           if !self.opening.start_native_file_open(program, current.app.id.clone(), current.instance_id, declaration, folder, label, source, self.prefs.active_terminology(), self.prefs.active_locale()) {
   ```
4. Same file, `finish_native_open`, directly before `imported.publish();` (without it a success notice is not shown):
   ```rust
           if let Some((text, severity, code)) = imported.told.clone() { self.chrome.show_transient_notice(text, severity, Some(&code)); }
   ```
5. Unused imports (warnings only):
   - `R/🎯️targets/🧊️wgpu/🔀️shell-actions/🦀️.rs` line 14: `use semio_renderer_wgpu_shell_dock::{ShellDockState, save_dock_skeleton_to_store, save_dock_ui_to_store};`
   - `R/🎯️targets/🧊️wgpu/🖐️shell-pointer/🦀️.rs` line 19: `use semio_renderer_wgpu_shell_plugins::PluginState;`

## What changed

### 1. OpenWindow
- `S/🪝️window-actions/⚙️settings-and-dock-persistence/🦀️.rs`: new `WindowActionsCtx::focus_window_kind` is the one open-or-raise verb (moved from the layouts file). The `OpenWindow` arm runs it synchronously, then queues the seed with the window's `windowId` and the shown `windowKindId`. A new window reserves a `shell.windowSplit` note on its topology publication, released once the body is published, as a dragged-in window does. A program that presents no windows is dropped with a log line, as React does. Refusals warn.
- `S/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🪟️layouts/🦀️.rs`: `framework_focus_window` only calls the verb; `focus_device` and the two notice codes moved out.
- Fixture conflict: the row "opens one window for two requests of one batch" expects `noted: ["world","world"]`. That is React reading a layout it has not re-rendered yet. Natively the window is noted once; the test dedups that column.

### 2. Import refusals
- `S/📂️doc-open/🎨️theme-file-import-and-accessibility/🦀️.rs`: `natural_file_told` (packed notice, framework then app `fault_notices`, "“file” was not imported." on refusal, the React "operation was refused ({code})" text for an undeclared code); `action-file-failed` added to `import_transfer_notice`.
- `…/📂️open.rs`: a refused completion fails the open with that sentence (shown in the open band); without a notice the text stays `natural-source.refused`. A success notice is kept in `NativeOpenedFile::told` (request 4).
- Only PDF "Open File" uses natural sources natively. File-taking actions (`fileMediaType`) are still not routed this way.

### 3. Natural source pages
- `R/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🎞️original-media/📂️natural-source.rs`: the full window protocol (`stream_carried`): up to N pages staged, cumulative receipt, resend past it, window shrink and grow, progress and cancel between any two crossings, completion receipt returned also when refused, 1 h completion deadline.
- **64 KiB pages are not active.** The guest in this copy takes them (up to 16 staged, `stage_natural_source_page`), but the native host cannot carry them: `Event::CommandIngressPage` holds a `FixedCommandPage` (4096 bytes), `kernel_turn_inputs_to_wit` allows one command page per turn, and `📥️original-media.rs` in kernel-core admits 4 KiB paging only. So not even single 64 KiB pages pass. `stream` uses `COMMAND_PAGE_CARRIAGE` (4096, 1); the bridge entry is unchanged.
- What the window needs (none of these files are F's):
  1. A kernel event carrying `Vec<(CommandPageCursor, Vec<u8>)>`.
  2. `🔌️plugin/🖥️host/🔗️wit-bindings/🔀️conversion` and `execute_turn`: call `stage-command-page` once per page before `poll`.
  3. Kernel-core queue admission and credits for that event.
  4. In `stream`, map `NaturalSourceCrossing::Pages` to it and pass `PAGED_CARRIAGE`.

### 4. Hidden panels
- `S/🪝️window-actions/🧩️session-and-topology/🦀️.rs`: pure functions `app_panel_leaves`, `shown_panel_tabs`, `shown_panel_leaf`, `hold_hidden_panels`, `due_panel_bodies`; the panel loop asks only for shown leaves and the tool-run panel.
- `S/🖐️pointer/⌨️keyboard-and-palette/🔁️deferred-menus/🦀️.rs`: the detached job list uses the same filter; `settle_pump_pending` and `settle_pump_step_inner` owe a partial refresh when a held panel is shown. The context menu function was not touched.
- The wgpu dock has no multi-body tabs (`units`), so that surface row has no native form.

### 5. Last picture
- Session-and-topology: window, panel and spawned-program documents stay until the successor is inserted, then the old one is retired. A refused spawned body of the same instance keeps its old document and session.
- One surface holds two documents for a moment; the detached refresh already did.
- Not covered: engagements, measures and tool sections (shell-windows) and World asset pages.

## Tests

| Mounted by | File | Proves |
|---|---|---|
| `semio-renderer-wgpu-shell-tests-chrome-3` | `ST/🪟️open-window/🦀️.rs` | every row of the `open-window` fixture; one batch, one window, one note |
| same | `ST/🧾️natural-file-notice/🦀️.rs` | EN/DE wording, sentences present in the React source |
| same | `ST/🙈️hidden-panels-and-last-picture/🦀️.rs` | `🙈️hidden-panel-fetch.json` surfaces and passes; held then fetched; refused bodies keep window and panel documents |
| `semio-renderer-wgpu-media-transfer` (`natural-source`) | `R/🎯️targets/🧊️wgpu/🎞️media-transfer/🧪️tests/🦀️.rs` | the four 100 MiB `roundTrips` rows (turns, offered), refused completion with notice, cancel, 4 KiB carriage |

`ST/🦀️.rs` got three `include!` lines.

## Unsure

- Compile: borrow and closure inference in `hold_hidden_panels` call sites and `natural-source.rs`; Send-ness of the `stream` future in the program bridge.
- The shell-level tests depend on `host_test_shell` behaviour (window "a" dock, hidden anchors by default, the fixture render reaching the refresh).
- Existing tests that expect a hidden app panel to get a document from a refresh would now fail; I found none by search, only shell-owned leaves, which are unaffected.
- `PAGED_CARRIAGE` carries `#[allow(dead_code)]` for the program-bridge mount.
