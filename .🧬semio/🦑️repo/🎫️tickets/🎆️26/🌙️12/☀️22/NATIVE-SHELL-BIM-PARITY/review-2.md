# Review 2: utility options rail and natural-source file actions (wgpu shell)

Read-only review of `/Users/ueli/.frz-native/tree` against `base`. Nothing was built or run, so every finding comes from reading the code.

R = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`,
S = `R/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging`,
B = `R/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu`,
P = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`.

## Findings, most severe first

### 1. A concurrent turn of the same instance swallows the guest's file receipt (high, confidence medium-high)

- The guest emits a pending natural-source receipt from any turn whose event was consumed (`P/⚛️reactor/🏃️runtime/🧰️ops/🎞️raw-media/📥️natural-source.rs:35-37`; `events.take()` in `P/⚛️reactor/🔄️turn/📨️event-dispatch/🦀️.rs:27` covers Wake and SurfaceVisible).
- It emits the terminal receipt once (`P/📜️declaration/🎞️media/📥️original-media/📥️natural-source.rs:160`).
- Native file actions hold no instance lane. `send_natural_files` (`B/🌉️program-bridge-entry/🦀️.rs:462-475`) submits one kernel request per turn, so renders, commands, `read_history` and blob completions run in between. React holds the lane for the whole transfer (`holdNaturalSourceLane`).
- A foreign turn drops the receipt. A command batch treats `NaturalSourceAck` as `Waiting` (`🧰️framework/🔨️modules/📡️replication/📡️wire/🎮️command/📥️ingress/🚚️batch-driver-behavior/🦀️.rs:41`), and render turns ignore `command_ingress`.
- The host then has `Pending` for Complete, never re-offers, and gets `Idle` until `COMPLETION_DEADLINE` of 3600 s (`B/🎞️original-media/📂️natural-source.rs:11,160-163`).

Input: a large IFC import, and during parsing the user orbits, selects or edits, so that the next instance turn after publication is not the transfer's Wake.

Wrong result: the task row stays for up to an hour and holds the app-wide file lane, so no other file action starts. Pressing Cancel then says "Import of x cancelled" (or a timeout says "was not imported") although the guest has applied the import. A pending page receipt is lost the same way (300 s).

The second file of a batch is exposed more, because settling the first one reads history and owes a full refresh.

### 2. A spawned app's file action can load into the focused document (high impact, narrow, confidence high for the path)

`S/🪝️window-actions/⚙️settings-and-dock-persistence/🎞️natural-file.rs:34-36` queues turn effects with a spawned owner. The `LoadDocument` and `LoadOperationDocument` arms (`…/⚙️settings-and-dock-persistence/🦀️.rs:274,286`) bind the load to `document_effect_session()`, the primary session, and ignore `action_owner`. The dispatch path refuses exactly this with `document.load-owner-not-focused` (`S/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🦀️.rs:339`); the file path has no such guard.

Input: space mode, a spawned app imports a file through an action whose guest answers with `LoadDocument`. Wrong result: the focused document is replaced or loaded with the other app's pack.

### 3. Switching document or spawned app cancels the import and discards its effects (medium, confidence high for the code, medium for impact)

`S/📂️doc-open/🎨️theme-file-import-and-accessibility/🎞️natural-file-task.rs:100-103` cancels when the instance is not the primary or spawned session. `🎞️natural-file.rs:34` then drops every polled effect when `!mounted`, including those of turns that finished before the switch and backbone messages of turns already under way. React checks `current()` only between files and aborts a transfer only on the task's Cancel.

Input: a spawned app is importing and the user activates another spawned app (the first instance stays alive). Wrong result: "Import cancelled", or an import already applied in the guest whose outgoing effects are never routed.

### 4. An import asked from a spawned window of the same app goes to the primary document (medium-low, confidence medium)

Direct UI actions queue effects with `action_owner = None` (`…/🎯️dispatch-action/🦀️.rs:368`). `queue_natural_files` then takes the first session with a matching controller, primary before spawned (`🎞️natural-file.rs:11-13`). With both sessions of one app kind the picked file enters the primary.

### 5. Cancel does nothing while the file action waits for the lane (medium, confidence high)

`🎞️natural-file-task.rs:82-86`: `lane.lock().await` comes first and the cancel token is checked only after it. The row says "Running 0/0" and stays until the running transfer ends, which with finding 1 can be an hour.

Input: start two imports, cancel the second.

### 6. Space does not activate a focused checkbox or button in the options (medium, confidence high)

Space is now diverted to the keyboard ladder for every retained control (`R/🎯️targets/🧊️wgpu/🧊️renderer/🛎️frame-actions/🎮️interaction-state/🦀️.rs:283`). `ui_event_from_key_action` returns `None` for Space unless a select or tree row has focus (`S/🖐️pointer/🖱️pointer-input/🔑️key-and-move/🦀️.rs:38-39`). The engine would toggle on `" "` (`focused_value_key_activation`, `focused_button_activation`), but it never receives it. The key no longer pans and does nothing else.

Input: Tab to an option toggle, press Space.

### 7. A keyed engagement session takes Enter and digits from a focused option checkbox or button (low-medium, confidence medium)

`S/🖐️pointer/⌨️keyboard-and-palette/⌨️keyboard/🦀️.rs:360-368` marks only text and number fields as `Typing`. A focused checkbox gives `Viewport` or `Window`, and the ladder at `:479` runs before the retained dispatch. `engagement_key_command` answers `Ignore` or `Select` for Enter and `Draft` for digits, so the checkbox never gets Enter. A retained control should count as `Control`.

### 8. A secondary press on the options reaches the canvas below (medium-low, confidence medium)

`retained_context_menu_window` prefers the window body over any floating surface (`S/🕹️input/⌨️keyboard-and-palette/🦀️.rs:248-255`). `open_context_menu` then runs `world3d_context_pick` against the window (`S/🖐️pointer/⌨️keyboard-and-palette/🔁️deferred-menus/🦀️.rs:463-464`), reached from the right press at `S/🍱️view-chrome/🖱️pointer-input/🦀️.rs:165`.

Input: right-click a gap in the options box over an object in a 3D window. Wrong result: the hidden object is selected and the canvas menu opens. Tree rows skip the pick. The Measures overlay shares the routing. Primary presses and canvas gestures are blocked correctly.

### 9. A focused field swallows F-keys, the context menu key and Shift+F10 (low, confidence high)

The new field block (`⌨️keyboard/🦀️.rs:486`) excludes only Escape and Ctrl, Meta and Alt chords. `rename_field_event` maps `Function(n)` and `ContextMenu` to KeyDown, and it returns before `is_context_menu_chord` at `:520`. The keyboard context menu and F-key shortcuts stop working while a field has focus.

### 10. Several files: no refresh between files that succeed without a notice (low, confidence high)

`🎞️natural-file.rs:39-43` refreshes on `finished || !told.is_empty()`. A silent success tells nothing, so history and views catch up only after the last file, unless a turn effect owes a refresh.

### 11. Large files move 4 KiB per guest turn (performance note, confidence high)

`stream` uses `COMMAND_PAGE_CARRIAGE` (`📂️natural-source.rs:21`); a 96 MiB IFC needs about 24,600 round trips. `PAGED_CARRIAGE` (64 KiB, 16 pages) at `:27` is unused behind `allow(dead_code)`.

## Found fine

- Chrome walk: phases run 10, 16, 11, 12, 13, 15, then 3. Phase 16 resets the document cursor, flag, rect and scalar, and each early return or exhausted paint opportunity ends the step.
- Option documents: retired and republished together with the Measures documents. Stale windows are retired, duplicates in the stale list are harmless, a failed publish keeps no document, and the testkit teardown includes them. Retirement on window close or app switch waits for the next Measures refresh, as Measures does.
- A tool change hides the old box at once (noted utility differs from armed); a folded or hidden rail releases the shell's content focus.
- Edits are addressed to the owning window (`window_pane_owner` knows the new suffix), sibling pane focus clearing includes the new surface, and two windows of one kind are keyed by instance.
- With a field focused, digits, Space, Tab and Enter go to the field, Ctrl and Cmd chords follow the normal ladder, and Escape reverts the draft. With no field focused a running gesture still gets Escape, Backspace and Delete.
- Transfer: an unfinished end with an issued loan sends Cancel; no turn is raced against cancel; effects of polled turns are applied once and in order while the instance stays mounted.
- Actions without a declaration and `originalMedia` requests take the old paths. Size and extension are checked before opening, then view-only.
- Disk reads and the dialog run off the UI thread. A dropped task cancels its token.
- Open File up to the limit is unchanged; above it, refusal and success notices are worded in EN and DE, and unpublished instances are destroyed.
- No clear compile error seen in the changed signatures, imports or Send bounds (not compiled).

## Not verified

- Whether `retained_content_height` gives the content extent for the Scroll root of the options tree. If it gives the viewport height, the box would cover the whole column above the rail.
- The changed test files were not reviewed for correctness.
