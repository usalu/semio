# 🔍️ CAD editor and viewer: interaction-quality audit (2026-12-24)

Scope: `ANY/✏️editor` (Rust wgpu guest), `ANY/👁️viewer`, and the framework pieces they use in `OS/♾️infinite/🌍️world` and `OS/📺️renderer`. Short names per `T/production/brief.md`.

**Method and evidence labels.** *Read* = established by reading source. *Run* = executed here (only `audit-ux-i18n.py` and a JSON scan of the interaction specs). *Assumed* = inferred, not confirmed. Nothing was compiled or run in the live app: the coordinator owns the compiler, so every UI behaviour below is untested in a running editor. Where a finding depends on the framework, that is marked.

Paths: `ANY/` = `CAD/🏅️standards/🔖️1/🪆️subsets/✳️any/`, `OS/` = `🧰️framework/🛍️products/💻️os/🔨️modules/`.

---

## 1. Ranked findings

Severity: **B** = blocks work, **A** = annoying, **P** = polish. Size: S, M, L.

### Blocks work

**F1. A refused commit ends the in-progress tool, and the refusal is shown only in a status row.** (B, M) — *Read.*
- `ANY/⚙️engine/🕹️interaction/🦀️.rs:1079`: `run.resumed = …filter(|_| !rejected)`, so a rejected commit returns no resumed session.
- `ANY/🧰️kit/🦀️.rs:947`: `runtime.engagement_session = run.resumed.clone()` → `None`. The session is gone.
- `ANY/🧰️kit/🦀️.rs:988-993`: a rejected run sets `engagement_step` to `Refused …`, which is shown as `Rejected: <text>` in the `engagement-step` status row (`ANY/🎭️modes/✏️edit/🦀️.rs:561`).
- *User experience:* place a corner that the kernel refuses ("the opening overlaps …", "pick a host"). The tool stops. Every value typed or picked so far is lost. The reason is one small line in the HUD, with no prompt and no notice. There is no test that asserts a session survives a refusal.
- *Fix:* keep the session in its current state on `Rejected`, and show the refusal as the active prompt and as a notice with a live-region role. Once the session survives, `ANY/🎭️modes/✏️edit/🦀️.rs:541` (`step_text = state_prompt(session)`) will hide the refusal, so it must be changed in the same step. Add a unit test that a refused commit keeps the session. The fix touches the engine and the render, so size M.

**F2. Enter does nothing, with no message, when the state has no confirm transition or the commit is not yet possible.** (B, S) — *Read.*
- `ANY/🧰️kit/🦀️.rs:1001-1012`: empty input looks for an `f` transition; if none exists, it only resets the step. No message.
- `ANY/🧰️kit/🦀️.rs:937`: `if !can_commit(session) { return Vec::new(); }` — no feedback.
- *User experience:* Enter is the natural confirm key. In a state without `f`, pressing it looks broken.
- *Fix:* when Enter has no target, set a refusal such as "Nothing to confirm yet: pick the next point" from the state's prompt. S.

*Note on the blocker rank:* F1 and F2 block a working session. Together with F3 they make the engagement loop unreliable.

### Annoying

**F3. The `cad-response` status row always reads `OK`.** (A, S) — *Read.*
- `ANY/⚙️engine/🕹️interaction/🦀️.rs:99`: `last_response: Option<String>` is never assigned `Some` in the CAD code (grep: no writes).
- `ANY/🎭️modes/✏️edit/🦀️.rs:561`: falls back to `labels.ok` → a permanent "OK". The row carries no information.
- *Fix:* delete the dead field and row, or write the last outcome into it (e.g. "Committed 1 object"). S.

**F4. Context menu offers Move, Rotate, Scale, Duplicate and Delete with nothing selected.** (A, S) — *Read.*
- `ANY/🪟️editor-and-interaction-scope/🦀️.rs:420-426`: the comment says the rows are "deliberately NOT gated" and "no-op on an empty selection at dispatch time". Silent no-op.
- *Fix:* gate the rows on a non-empty selection; show a disabled reason otherwise. S.

**F5. No keys for delete, duplicate or the transform commands.** (A, S) — *Read.*
- `ANY/🧭️app-manifest/🦀️.rs`: no `.with_keys`/keybinding is declared anywhere in ANY/✏️editor. `deleteObject` (line 71, 115, 143), `duplicateObject`, `translateSelection`, `rotateSelection`, `scaleSelection`, `renameNode`, `saveCurrent` (105), `loadRawRequest` (106), `toggleSun`, `setProjection` have no shortcut.
- The framework default set is only `mod+z`/`mod+y` (undo/redo), `mod+a`, `Escape` (`OS/🛂️manifest/🧱️app-surface/🕹️interaction-window-bodies/🦀️.rs:80-81`), and clipboard keys (below).
- *Fix:* declare `Delete`/`Backspace` → `deleteObject`, `mod+d` → `duplicateObject`, `mod+s` → `saveCurrent`, `mod+o` → `loadRawRequest`, `F2` → `renameNode`, `g`/`r`/`s` → the gumball modes. Check collisions with the spec keys (F9). S–M.

**F6. Framework clipboard keys are attached to the CAD editor, but no CAD clipboard handler exists.** (A, unverified, possibly B) — *Read; runtime unverified.*
- `OS/🔌️plugin/🏗️builder/🧩️app/🏗️try-build-definition/🦀️.rs:168`: `clipboard_command_definitions()` is merged into every non-viewer app.
- `OS/🛂️manifest/🕹️actions/⏪️history-and-host-event-actions/🦀️.rs:179,182,185`: `mod+c` (Copy), `mod+x` (Cut, "removes the current selection from the artifact"), `mod+v` (Paste).
- `ANY/✏️editor` contains no clipboard code (grep: none).
- *Risk:* `mod+x` may delete the selection with no confirmation, or do nothing. Either way it is listed as a working CAD command.
- *Fix:* either implement copy/cut/paste for CAD objects or exclude them for the CAD app (`viewer_rejects_action`-style filter). Verify in the running editor before release. S (exclude) / L (implement).

**F7. `applyTransformation` is in the palette but always refuses.** (A, S) — *Read.*
- `ANY/🧭️app-manifest/🦀️.rs:78,124`: palette entry; the description says "refused until its derivation rules exist".
- `ANY/🎮️commands/🔄️transform/🦀️.rs:102`: returns the refusal.
- *Fix:* `in_palette(false)` until the rules exist. S.

**F8. The palette cannot start any drawing or creation tool.** (A, M) — *Read.*
- Interaction tools (Box, Line, Circle, …) start only through the engagement HUD list or by typing a key (`ANY/🧰️kit/🦀️.rs:997`). The only starter command, `engagementPossibleSelect`, is `in_palette(false)` (`ANY/🧭️app-manifest/🦀️.rs:92`).
- The palette's "Add Object" creates an object immediately with no placement step (see F12).
- *Fix:* expose each interaction as a palette command (`Tool: Box`, …) so the palette is a complete command surface. M.

**F9. Live previews are missing at 30 pick/select/ready steps.** (A, M) — *Run (JSON scan of `ANY/📚️examples/.../🕹️interactions/*.json`).*
- 30 machine states have a prompt but no preview, cursor, anchor or snap item (`T/production/audit-ux-states.py`, run; output summarised here).
- Examples: `📐️spatial.shape/🕹️interactions/🗺️constructSurface.json` → `choose_mode`, `pick_face`, `extrude_after_curve`, `loft_run`; `📏️length.json` → `selectA`, `ready`; `🟨️area.json` → `selectFace`, `ready`; `🧴️volume.json` → `selectSolid`, `ready`; `🌀️sweep1.json` → `select_rail`; `🌪️sweep2.json` → `select_first_rail`; `⚓️createAnchor.json` → `selectHost`; `🏠️constructRoof.json` → `eave_pick`; `🚢️constructHull.json` → `footprint_pick`; `🚧️constructExternalWall.json` → `baseline_curve`, `baseline_face`; `🧱️constructBasePlate.json` → `plate_face`; `🏛️constructReinforc-411bd6.json` and `🚧️constructReinforc-e8fc67.json` → `*_curve`, `*_face`; `🛡️constructReinforc-c38891.json` → `outer_pick`; `🧱️constructOneWayRe-72a083.json` → `slab_pick`; `🔣️constructLineElem-…` → `node_curve`; `🔣️constructSurfaceE-…` → `surface_face`; `🔣️constructSolidEle-…` → `solid_face`; `〰️constructCurve.json` → `choose_mode`.
- Every such state shows only a text prompt. The candidate under the cursor is highlighted only by the generic hover, which is framework-owned (*assumed*).
- *Fix:* add a candidate-highlight and ghost preview per pick state, and draw the choice options (not just text) for `choose_mode`. Per-spec JSON work, so S per file, M in total.
- *Not a finding:* `idle` and `committed` states have no display and no prompt. That is correct.

**F10. Engagement input placeholder reads "Action", and the typed grammar is undocumented.** (A, S) — *Read.*
- `ANY/🗣️terminology/🦀️.rs:48` (`Action` / `Aktion`), used at `ANY/🎭️modes/✏️edit/🦀️.rs:548`.
- The input also accepts `dist 3`, `SetHeight 3`, `Set<field> n`, bare numbers, and tool keys (`ANY/⚙️engine/🕹️interaction/🦀️.rs:939`). None of this is shown.
- *Fix:* placeholder such as "Key, value or command (e.g. f, 3, dist 3)" in both languages, and list the grammar in the help. S.

**F11. Digit and multi-letter tool keys collide with typed values and are hard to reach.** (A, M) — *Read (spec keys) + read (parse order).*
- `📐️spatial.shape/🕹️interactions/` uses digits as tool keys: `0` extrudeCrv, `1` scale1d, `2` plane, `3` scale3d, `4` mirror, `5` split, `6` join, `7` explode, `8` fillet, `9` chamfer.
- `ANY/⚙️engine/🕹️interaction/🦀️.rs:939-994`: a number is a value in numeric states; in idle the same digit starts a tool. The rule is invisible to the user.
- Two-letter keys `cc` (constructCurve) and `cr` (createAnchor) are reachable only by typing the whole token; `c` alone starts Circle. No prefix or hint.
- *Fix:* reserve digits for values, move tool keys to letters, or show a key palette. M.

**F12. A catalogue click creates an object at once, with no preview or placement.** (A, M) — *Read.*
- `ANY/📌️panels/🛍️catalogue/🦀️.rs:39`: each row runs `addObject`. `ANY/🧵️retained-command-tools/➕️add-object/🦀️.rs:1`: "publishes a leaf". The Box tool, by contrast, has a full corner-by-corner preview. Two creation paths with different UX.
- *Fix:* make the catalogue start the matching engagement (same as the HUD list). M.

**F13. Right-click during an engagement is not a cancel.** (A, S) — *Read (framework; runtime unverified).*
- `OS/♾️infinite/🌍️world/🧵️interaction/⚙️authority-core/🦀️.rs:379-380`: a right press is recorded and routed to a non-primary pick. No engagement cancel is wired to button 2.
- `ANY/⚙️engine/🕹️interaction/⌨️line/🦀️.rs:37`: `"rightclick" => None` — the key vocabulary has no right-click binding either.
- *Fix:* right-click during a session cancels one step (like Escape); right-click idle opens the context menu. S.

**F14. Escape, `x` and Backspace/`u` are overloaded.** (A, S, verify) — *Read.*
- `ANY/⚙️engine/🕹️interaction/⌨️line/🦀️.rs:35-43`: `x` = cancel and also Escape; `u` = step back and also Backspace; `f` = confirm and also Enter.
- In idle, Escape clears the selection (`OS/🛂️manifest/🧱️app-surface/🕹️interaction-window-bodies/🦀️.rs:80`). In a session it should cancel. Whether the framework's yield rule (`"only the framework's escape and mod+a selection defaults yield to an app's own binding"`, `OS/🛂️manifest/⌨️shortcuts/🦀️.rs:225`) gives session cancel priority is *assumed*.
- `x` is also the Copy tool key in `spatial.shape`, and `u` is `placeColumn` in `aec.building`. Backspace also edits text in the input field.
- *Fix:* one documented priority: in a session Escape cancels the step, a second Escape ends the session, and Backspace edits text when the field has focus. S.

**F15. Refusal wording is developer phrasing, and subjects show raw ids.** (A, M) — *Read.*
- `ANY/⚙️engine/🕹️interaction/🚫️refusal/🦀️.rs` examples: "a part or opening has no finite, positive box" (InvalidBox), "{subject} has no kernel solid" (NoKernelSolid), "unknown commit action {subject}" (UnknownAction), "{subject} is not in the document" (NotInDocument).
- `refusal/🦀️.rs:140`: `unwrap_or_default()`: a refusal with no subject reads " is not in the document" (leading space).
- The subject is an internal id (`{subject}`), not the object's displayed name.
- *Fix:* rewrite each refusal as an action ("Pick a host face first", "The opening overlaps the window in Wall 2"), resolve ids to names with `object_name`, and review both languages. M (about 80 strings).

**F16. Hard-coded English-only, or bilingual-inline, strings that bypass the catalogue.** (A, S) — *Read.*
- English only, user-visible through a Fault: `ANY/🎮️commands/📥️io/🦀️.rs:44` ("This spatial document needs an archive-capable import route…"); `ANY/🧵️retained-command-tools/📥️import-file/🦀️.rs:61` ("Cad file import was cancelled before conversion"); `ANY/🎮️commands/🔄️transform/🦀️.rs:102` (duplicates the bilingual `cad.apply.transformation-unavailable` notice, so the two texts disagree); `ANY/🧵️retained-command-tools/🪆️child-edit/🦀️.rs:41`; `ANY/👁️viewer/🦀️.rs:143` ("Unknown body: …").
- Inline bilingual, not in the catalogue: `ANY/🧰️kit/🪧️step/🦀️.rs:77` ("Mehrdeutig" / "Ambiguous"); `ANY/🎭️modes/✏️edit/🦀️.rs` (`"Looking along the drag axis…"` in `state_prompt`, `ANY/⚙️engine/🕹️interaction/🦀️.rs:905`).
- Developer strings that can reach the user: `ANY/📌️panels/🗿️artifact/🦀️.rs:49,70,90,126,140` ("cad tree key admission failed", …); `ANY/🧰️kit/🦀️.rs:290,316,347,358`; `ANY/🎚️config/🦀️.rs:289-323`; `ANY/🎭️modes/✏️edit/🪟️windows/🎚️config/🦀️.rs:298-316`.
- *Fix:* route every user-visible string through `LocalizedLabel` or `CAD_IMPORT_NOTICE_TEXTS`; keep developer codes behind a generic message. S–M.

**F17. Empty states: nothing tells the user what to do.** (P, S) — *Read.*
- Properties panel with no selection shows only Schema, Utility and an object count: `ANY/📌️panels/🔍️inspection/🦀️.rs:221-228`. No "Select an object to edit it".
- Document tree: empty pane sections use `window_section` with no placeholder (`ANY/📌️panels/🗿️artifact/🦀️.rs:151`), whereas references use `window_section_or_placeholder` with "(none)" (line 156). Inconsistent; what an empty section looks like is *untested*.
- Viewer with an empty document: no message at all (`ANY/👁️viewer/🎭️modes/👁️view/🪟️windows/📐️shape/🦀️.rs:59-70`).
- *Fix:* one empty-state line per section and a "select an object" hint in the inspector. S.

**F18. The viewer does not frame the document on open.** (A, S) — *Read.*
- `ANY/👁️viewer/🎭️modes/👁️view/🪟️windows/📐️shape/🦀️.rs:59-70`: `world_scene` sets a default camera and never sets `fit_json`.
- The editor does: `ANY/✏️editor/🎭️modes/✏️edit/🦀️.rs:432` (`scene.fit_json = Some(world3d_fit_json(…, CAD_FIT_PADDING, …))`).
- *Fix:* set `fit_json` in the viewer as the editor does. S.

**F19. The viewer has no hover, no selection, no names, and no panels.** (A, M) — *Read.*
- `…shape/🦀️.rs:68-69`: `|_| false` for hover and selection; `world3d_selection_json("rectangle", &[], None)`.
- `create_cad_viewer` (`ANY/👁️viewer/🦀️.rs`, manifest section): no `panel_tab_def` calls, so no Inspection, Document or Catalogue tab. Only the Shape window is declared; Building, Energy and Structure are not shown (the mode comment says this is a follow-up).
- *Fix:* add hover and selection feedback (read-only), an Inspection panel with names and counts, and the other windows. M.

**F20. The viewer draws every object in one flat grey, not in the editor's typology colours.** (P, S) — *Read.*
- `…shape/🦀️.rs:68`: `|_| "#8da0af".into()`. The editor uses `resolve_typology_style` (`ANY/✏️editor/🎭️modes/✏️edit/🦀️.rs:115`).
- *Fix:* use the same typology colour function. S.

**F21. Presence of other users is not shown anywhere in the CAD code.** (A, M, verify) — *Read.*
- `ANY/✏️editor/👥️presence/🦀️.rs:21`: presence carries camera and engagement step; "peer mesh selection/hover now broadcasts via the framework's typed PresenceInteraction". No CAD render code for peers (grep: none in the editor or viewer).
- Viewer presence is `NoPresence` (`ANY/👁️viewer/👥️presence/🧬️schema/🦀️.rs:6`); the viewer has no presence at all.
- *Fix:* confirm the framework draws peer cursors and selections for CAD panes; if not, add peer markers in the HUD and the scene. Verify at runtime first.

**F22. Accessibility: the CAD code sets no accessible names, roles, focus order or live-region rules.** (B if the framework does not cover it, otherwise A; verify) — *Read (CAD); framework unverified.*
- No `aria`/`role`/`live` in `ANY/✏️editor` or `ANY/👁️viewer` (grep).
- Live-region candidates are status row ids: `engagement-step`, `cad-response`, `engagement-result` (`ANY/🎭️modes/✏️edit/🦀️.rs:561`). Whether they are announced is unknown.
- Focus order is whatever the layout gives (four quadrants, `ANY/🎭️modes/✏️edit/🦀️.rs:81`). Icon-only controls use `icon_id` (e.g. `move-3d`, `cad-shape`); their accessible names are not set by CAD.
- *Fix:* check the framework accessibility tree (`OS/📺️renderer/…/🔬️introspection`) on the CAD surfaces; name every control; make refusals and prompts a polite live region; set a deterministic focus order (HUD, then panels). M.

**F23. Customisable settings: the sun colour is stored but not settable, and there is no preferences surface.** (A, M) — *Read.*
- `ANY/✏️editor/🎚️config/🦀️.rs:38-43`: `CadSunConfig.color`, but the commands are `toggleSun`, `setSunAzimuth`, `setSunElevation`, `setSunIntensity` only (`ANY/🧭️app-manifest/🦀️.rs:98-101`).
- Config schema (`ANY/✏️editor/🎚️config/🧬️schema/🔣️.json`): selection, hover, example id, contributions. No user-facing preferences (units, precision, decimal separator, grid, default tool).
- *Fix:* expose sun colour as a command; add a preferences panel for units, display precision and the default tool. M.

**F24. Several labels are jargon or inconsistent.** (P, S) — *Read.*
- "Save Selected", "Save Current", "Save In Play" (`ANY/🧭️app-manifest/🦀️.rs:103,105`) — these export files (`describe` at 129 says "Exports"), yet the label says *Save*. "Import CAD File" (106) and "Import CAD File Content" (79, hidden) are two names for one concept.
- "Dislocate / Versetzen" (utility, `ANY/🧭️app-manifest/🦀️.rs:12`), "Mesh / Netz" (`ANY/🧭️app-manifest/🦀️.rs:31`), "Designing with Existing Stock / Entwerfen mit Bestand" (60).
- `ANY/🗣️terminology/🦀️.rs:58`: "object(s) committed" / "Objekt(e) übernommen" — "3 object(s) committed" reads badly.
- *Fix:* rename Save → Export; one import name; plain-language labels; plural forms. S.

**F25. Interaction prompts are dense prose of single-letter keys.** (P, M) — *Read.*
- `📐️spatial.shape/🕹️interactions/📦️box.json`, state `first_corner`: "Click the first corner. P corner to corner, D diagonal, T three points, V height first, E from center, M next".
- `ANY/⚙️engine/🕹️interaction/🦀️.rs:923`: fallback shows the raw state name (`session.state.replace('_', " ")`). Only reached if a spec has no prompt, so it is low-impact.
- `ANY/⚙️engine/🕹️interaction/⌨️line/🦀️.rs:47-58` already has `key_caps` (chips such as "f ⏎"). The prose duplicates what the HUD shows.
- *Fix:* prompt says the goal ("Click the first corner"); keys appear as chips from `key_caps`. M across specs.

**F26. Viewport keyboard docstring disagrees with the code.** (P, S) — *Read.*
- `OS/♾️infinite/🌍️world/🧵️interaction/🦀️.rs:401`: the docstring says "arrows orbit by 15°", the constant is `26.179_938`. The unit is not stated, so this may be pixels. Confirm and fix the comment.

### Positive findings (kept as reference, not ranked)

- Gumball drag: Enter releases, Escape drops (or cancels when streamed), axis keys lock, digits type a value, and a live readout runs during the drag (`OS/♾️infinite/🌍️world/🧵️interaction/🦀️.rs:376-395`). This is the model for the engagement loop.
- Undo and redo are present for every editor (`OS/🔌️plugin/🏗️builder/…/🦀️.rs:164`; `mod+z`, `mod+y`).
- The step line and readout have a tone system (`✓`, `!`, `✗`, `ANY/🎭️modes/✏️edit/🦀️.rs:567`).
- The export notices are bilingual and say what the file loses (`ANY/🎮️commands/📥️io/🦀️.rs:104-120`).
- The refusal table has an English and a German text for every code (`refusal/🦀️.rs:23-120`).

---

## 2. Command matrix (palette, menu, keyboard)

| Command | Palette | Context menu | Toolbar / HUD | Keyboard | Note |
|---|---|---|---|---|---|
| Undo / Redo | yes | — | — | `mod+z` / `mod+y` | ok |
| Select all / Clear selection | — | — | — | `mod+a` / `Esc` | Esc overload (F14) |
| Copy / Cut / Paste | yes (inherited) | — | — | `mod+c/x/v` | no CAD handler (F6) |
| Add Object (catalogue) | yes | — | catalogue rows | — | immediate, no preview (F12) |
| Interaction tools (Box, Line, …) | **no** | — | idle HUD list | spec keys | palette cannot start (F8) |
| Translate / Rotate / Scale Selection | yes | yes | — | — | no keys (F5); no-op when empty (F4) |
| Duplicate Object | yes | yes | — | — | no key (F5) |
| Delete Object | yes | yes (destructive) | — | — | no `Delete`/`Backspace` (F5) |
| Apply Transformation | yes | — | — | — | always refused (F7) |
| Rename Node | yes | — | — | — | no key |
| Import CAD File | yes | — | — | — | no key (F5) |
| Save Current / Selected / In Play | yes | — | — | — | "Save" labels for export (F24) |
| Set Active Example | yes | — | — | — | one example only |
| Sun toggle / azimuth / elevation / intensity | yes | — | — | — | no keys; colour not settable (F23) |
| Projection | yes | — | — | — | no key |
| Engagement submit / abort / repeat | no | — | HUD buttons | Enter / Esc (in session) | — |

---

## 3. Translation and string audit (run)

Script: `T/production/audit-ux-i18n.py` (read-only; prints to stdout; run with `python3`). Output summary:

- **Rust label pairs** (`native(en, de)` in `ANY/✏️editor`, `ANY/👁️viewer`, outside tests): 0 empty, 5 identical: `Position`, `Id`, `Schema`, `OK` (`ANY/🗣️terminology/🦀️.rs:37,42,46,49`), `Format` (`ANY/🧭️app-manifest/🦀️.rs:107`). These are valid German loanwords; keep them and say so.
- **Spec labels** (`ANY/📚️examples/.../*.json`, `label` objects with `native` and `reuse`): 0 missing `de`, 0 missing `en`. Identical en/de values: `Start` (43 transitions), `Radius`, `Material`, `Loft`, `Sweep 1`, `Sweep 2`, `Δx`, `Δy`, `Δz`. Acceptable loanwords; confirm.
- **Prompts without `de`**: 0.
- **Interaction keys**: 0 missing, 0 colliding within a model (checked per model folder). Cross-pane collisions: the building pane presents `aec.building` + `aec.building.concrete` (keys `b`, `p` vs the building keys — no overlap), so no collision there either. The shape pane shows only `spatial.shape`.
- **Hard-coded literals that look user-visible** (129 candidates; the filter is loose). The user-facing ones are listed in F15 and F16. Most of the rest are developer `Fault` codes and `format!` glue.

Not verified: whether each `Fault` message reaches the user unchanged or is replaced by a notice-table text (`ANY/📣️fault-notices/🦀️.rs:9`). This decides whether the English-only messages in F16 are visible.

---

## 4. Ranking summary

1. F1 refused commit ends the tool (B, M)
2. F2 Enter silent no-op (B, S)
3. F6 clipboard keys with no handler; `mod+x` risk (A→B, S/L, verify)
4. F9 30 pick/ready steps without preview (A, M)
5. F22 accessibility unknown; live regions and names (B/A, M, verify)
6. F5 no keys for delete, duplicate, transform, save (A, S)
7. F8 palette cannot start tools (A, M)
8. F15 refusal wording and raw ids (A, M)
9. F16 English-only and developer strings (A, S–M)
10. F12 catalogue creates immediately (A, M)
11. F4 context menu no-ops (A, S)
12. F7 Apply Transformation always refused (A, S)
13. F3 `cad-response` always OK (A, S)
14. F10 "Action" placeholder; hidden grammar (A, S)
15. F11 digit and multi-letter keys (A, M)
16. F13 right-click not cancel (A, S)
17. F14 Escape/`x`/Backspace/`u` overload (A, S, verify)
18. F18 viewer no auto-frame (A, S)
19. F19 viewer: no hover, selection, panels, other windows (A, M)
20. F21 presence not shown (A, M, verify)
21. F23 sun colour and preferences (A, M)
22. F17 empty states (P, S)
23. F24 labels: Save vs Export; jargon (P, S)
24. F25 prompt prose (P, M)
25. F20 viewer flat colour (P, S); F26 docstring (P, S)

---

## 5. Untested

- No compile, no run, no screenshot. Every "Read" finding needs one look in the running editor before it is treated as fact. The three that matter most to verify first: F1 (refused commit drops the session), F6 (clipboard keys), F22 (accessibility tree).
- Framework-owned behaviour is marked *assumed* where it applies: hover highlight, presence rendering, live regions, the Escape yield rule, and the context-menu open path (F13).
- The i18n script flags identical strings and hard-coded literals by pattern; it does not judge translation quality, which needs a native German reviewer.
