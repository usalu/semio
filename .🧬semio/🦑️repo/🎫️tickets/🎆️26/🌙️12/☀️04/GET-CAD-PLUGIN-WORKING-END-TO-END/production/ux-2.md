# 🔍️ Open UX findings, second pass (2026-12-24)

No Rust was compiled or run, and no TypeScript was type-checked. **Run:** the three.js view oracle (passes), the three `contextOptions` rows against the TypeScript `engagementContextOption` (pass), Python scans of shortcuts, tool keys and prompts, and a JSON parse of all CAD fixtures and specs. Everything else is **read**.

`I` = `ANY/✏️editor/⚙️engine/🕹️interaction`, `E` = `ANY/✏️editor`, `V` = `ANY/👁️viewer`, `S` = `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging`, `UI` = `🧰️framework/🔨️modules/🖱️ui`.

## Findings

| Finding | Change | Files |
|---|---|---|
| F9 ghost | A pick, select or confirm step that draws nothing now outlines what it already holds, else everything its `accept` list can take (at most 256 segments). This is one engine rule, not per-spec JSON | `I/👻️ghost` (new), `I/🖼️display`, `I/🔎️index` |
| F11 tool keys | No digit keys left: `ex sx pn sc mi sp jn xp fi ch`. Also fixed two real duplicates the audit missed: angle `ag`→`an`, draft `dr`→`df` | 12 specs in `📚️examples` |
| F13 right-click | A plain right click (no drag, no modifier) over the viewport of a running tool takes the option the spec binds to the right button, else the step-back option, else aborts. A right drag still pans. Idle keeps the context menu. Generic for every app with engagements | `UI/…/🤝️window-engagement/⌨️keys`, `UI/🔨️modules/⌨️engagement-keys` (+ shared fixture), `S/🍱️view-chrome/🖱️pointer-input`, `S/🕹️input/🔖️identity-and-types`, `shell-view-chrome` import, `UI/🧱️elements/{🪟️Window,🔍️WindowSearch}` |
| F20 viewer colours, windows | Authored or inherited colour, else typology colour; layer visibility applies; Building, Energy and Structure windows in the editor's quad layout; the properties panel covers all panes. **The editor also ignored authored colours** (it always passed the typology colour); fixed | `V/**`, `E/🎭️modes/✏️edit` |
| F21 presence | A named ring on each object a peer selected, a named cross on the one they point at (editor and viewer). Uses the framework's `PresenceInteraction`; neither renderer drew it | `🚪️io/…/🌍️world-scene`, `E/🧰️kit`, `E/🎭️modes/✏️edit`, `V` |
| F23 preferences | Grid step (0.1, 0.25, 0.5, 1, 5 m) per window, persisted local: command `setGridStep`, palette and window options, four schema twins and fixtures. Snap kinds were already there | config, window config schema, view command, manifest, command table, fixtures |
| F25 prompts | 202 prompt pairs rewritten in EN and DE: the goal and "or type X", no key lists. Shift hints kept, "Alt: no snap" dropped. A law caps length and forbids key lists | about 80 specs; two pinned assertions updated |
| F26 docstring | Not a bug: 26.18 px × 0.01 rad/px is 15°. No change | — |
| Found on the way | A paste whose geometry did not travel left a dangling brep reference. It is now refused | `E/🧰️kit/📋️clipboard` |

## Shortcuts (task 2)

Conflicts found in the old set (read from the matcher and known OS and layout chords):
- Ctrl+Alt is AltGr on German Windows and Linux, so `mod+alt+2/3/7/9/0` typed characters.
- `[` and `]` with Alt never match off macOS (the wgpu matcher rejects them).
- `mod+alt+t` is the Linux terminal; `mod+alt+l` is downloads or screen lock; `mod+alt+u` is view source.

New set:

| Commands | Keys |
|---|---|
| Views 1–7; zoom all, zoom selection | `mod+alt+shift+1…7`; `mod+alt+shift+0`, `+9` |
| Shaded, edges, x-ray, wireframe | `mod+alt+s`, `g`, `x`, `mod+alt+shift+v` |
| Pick filter | `mod+alt+shift+p` |
| Section toggle, flip, forward, back | `mod+alt+y`, `mod+alt+shift+y`, `x`, `z` |
| Lock, unlock, unlock all | `mod+alt+z`, `mod+alt+shift+g`, `a` |
| Unchanged | isolate/end, hide/others, show all, construction plane, delete, `shift+` tool letters |

Law: `declared_shortcuts_collide_with_nothing` checks the declared bindings against `🧪️tests/🧫️fixtures/⌨️shortcut-conflicts`, the shell's `shell.json`, AltGr and each other. The reserved lists are written from knowledge, not measured on the systems.

## Tests (task 3)

- New `E/🧪️tests/🔬️unit/📋️visibility-and-clipboard` (in the `commands-engagement` suite): one-step undo of hide and lock over two objects, cut skips locked objects, paste into another document, paste without geometry refused, isolation leaves the document unchanged.
- **Gap:** undo is driven through `patchSelection`, which shares the leaves of hide and lock. Cut, hide-selected and lock-selected are not dispatched with a live selection, and cut's one-step undo is not tested.
- The three.js view oracle now runs in `verify cad-document-contract`.
- Other new laws: ghost, grid step, prompt brevity, viewer windows, colour and peer marks, right-click option (Rust and TS share the fixture).

## Not done

- **F22 focus order:** nothing changed. Read: the wgpu keyboard ring is chrome controls, then dock windows in layout order. No accessibility tree was inspected in a running app.
- **F23 units:** not done. Units must convert typed values, readouts, annotations and panels together; a display-only setting would mislead typed input.
- **F21:** peer marks use one neutral tone (no per-peer colour), and there is no free-moving peer cursor; that needs a new presence field.
- **F20:** the typology crate still sits under `✏️editor/⚙️engine`, and the viewer now depends on it. It should move to a neutral folder.
- **F9:** states that only offer modes (`choose_mode`) show no ghost.

## Untested, check first

1. Compile: interaction, kit, config, commands, modes, editor, viewer (new `typology` dependency, so `Cargo.lock` changes), `play`, `ui-declaration`, `shell-input`, `shell-view-chrome`.
2. Existing engine tests that expect an exact preview item list in a pick step may now see ghost segments.
3. Right-click in both renderers; `Window.tsx` and `WindowSearch.tsx` are not type-checked. React finds the viewport by `[data-camera-json]`.
4. Whether a presence change alone re-renders the world scene.
