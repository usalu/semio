# CAD interaction quality: fixes for `audit-ux.md`

**Nothing was compiled or run.** Every change rests on reading; the only thing executed is a JSON parse of the edited retained-jobs fixture. Other sessions landed the `cad-next` patches, layers and construction planes in the same files while this work ran; the last reads showed both sides present.

`E` = `ANY/✏️editor`, `V` = `ANY/👁️viewer`, `S` = `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging`.

## Changed

| Finding | Change | Files |
|---|---|---|
| F1 refused commit ends the tool | `apply_event` holds the step a commit was entered from (context `beforeCommit`); `reopen` restores it, so picks and typed values survive. The reason leads the step line (`✗ Rejected: … · prompt`) and is raised as a notice | `E/⚙️engine/🕹️interaction`, `E/🧰️kit`, `E/🎭️modes/✏️edit`, `E/🎮️commands/🤝️engagement` |
| Notice not shown natively | The wgpu shell ignored `Effect::Notify`; it now shows it as the transient notice (a polite status) | `S/🪝️window-actions/⚙️settings-and-dock-persistence` |
| F2 silent Enter | Enter commits when possible, else says "Nothing to confirm yet" or "No tool is running" (`CadStep::NotYet`, `NoTool`) | `E/🧰️kit`, `…/🪧️step`, `E/🗣️terminology` |
| F3 `cad-response` always OK | The row reports the last outcome and is absent when there is none | `E/🎭️modes/✏️edit` |
| F4 menu rows that do nothing | Move, rotate, scale, duplicate, delete are disabled with a reason without a selection | `E/🪟️editor-and-interaction-scope` |
| F7 Apply Transformation | Removed from the palette | `E/🧭️app-manifest` |
| F8 palette starts no tool | New command `startTool` (palette form over all tools) with shortcuts `shift+` l line, p polyline, c circle, a arc, e plane, b box, w wall, s slab, o column, m beam. A tool of another view is refused with the reason | manifest, command table, action decoding, retained tools, fixtures, engagement commands, kit |
| F8 palette commands had no window | The shell addresses an app command without a window to the focused one; without this the started tool's window state would be dropped | `S/🔀️actions/📨️command-dispatch/📨️dispatch-app-switch` |
| F9 what is picked | HUD row `Picked: n` (the viewport already outlines picks; prompts exist for every non-idle state) | `E/🎭️modes/✏️edit` |
| F10 placeholder | "Key, value or command (f, 3, dist 3)" | terminology |
| F12 catalogue drops at the origin | A row starts the drawing tool (with preview) in the focused view that offers it, else in the first that does | `E/📌️panels/🛍️catalogue`, `E/🦀️.rs`, kit |
| F15 wording and raw ids | Five refusals reworded; an object subject is named in the notice and reads "the selected object" in the HUD | `…/🚫️refusal`, `…/🪧️step` |
| F16 strings | "Ambiguous" moved to the labels; the spatial import fault fills `{format}`. The other cited faults already resolve through notice codes | step, `E/🎮️commands/📥️io` |
| F17 empty states | Inspector says to select an object; empty document sections show "(none)" | `E/📌️panels` |
| F18, F19 viewer | Frames on open, hover and selection (own `cad` domain), object names, read-only properties panel in English and German | `V/🦀️.rs`, `V/🎭️modes/…/📐️shape`, `V/📌️panels/🔍️inspection` (new) |
| F22 live region | The active window's running step is a polite status node `shell.tool-step` | `S/🪀️view-panels/🎨️theme-file-import-and-accessibility` |
| F24 labels | "Export Selected" and "Export Model"; singular and plural commit messages | manifest, terminology |

## Tests added (not run)
- Engine: `a_commit_ready_session_reopens_in_the_step_its_last_event_was_given_in`.
- Probes: `a_confirmation_a_state_cannot_take_is_answered_and_keeps_the_tool`; the empty-line law now expects "No tool".
- Hosted openings: the refused-door test now continues with the same tool and cuts (renamed).
- Manifest: `every_catalogue_typology_and_tool_shortcut_has_a_tool`; palette lists updated.
- Viewer: `the_view_frames_the_document_and_marks_what_is_selected`, `the_property_panel_names_what_is_selected_in_both_languages`.
- No third-party comparison was added; these are behaviour laws.

## Untested, check first
1. Compile of all touched crates (kit, modes, commands, editor, panels, viewer, engine, wgpu shell).
2. In the running app: the refusal notice, `startTool` from the palette (window addressing), catalogue rows, viewer hover and selection (no `interaction_topology` is declared, as in the editor).
3. Whether the shell delivers Enter on an empty action line.
4. Shortcut conflicts of the `shift+` letters (`shift+l` is also node-graph tidy, another surface).
5. Window-state size: `beforeCommit` repeats the context once.

## Not done
- F5, F6, F14: keyboard and clipboard, owned by another session.
- F11 (digit and two-letter tool keys): a keyboard vocabulary decision, left with that owner.
- F13 (right-click cancels a step): needs a change in the framework viewport's button routing.
- F20 (viewer typology colours): the colour table is a crate under `✏️editor`, which a viewer may not import; it has to move first. Viewer building, energy and structure windows are also still missing.
- F21 (presence of others), F23 (sun colour, preferences), F25 (prompt prose in ~60 specs), F26 (docstring): not touched.
- F9: no new per-spec ghost previews.
- F22: no explicit focus order was set and control names were not audited in the running accessibility tree.
- `CadEngagementScratch.last_response` is now unread; removing it touches the landed constructors.
