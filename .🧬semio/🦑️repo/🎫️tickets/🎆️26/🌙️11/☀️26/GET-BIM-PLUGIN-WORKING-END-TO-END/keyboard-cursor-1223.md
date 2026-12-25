# ⌨️ Keyboard cursor for plan, section, sheet (design, 2026-12-23)

`E` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`, `B` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`. Read from code, nothing run.

## 1. Decision
- **Use the cursor the host already has** (`E/📐️Canvas2dHost/🎯️keyboard-cursor/🟦️.tsx`, wgpu twin `canvas_keyboard_key` in `E/🎞️Scenes/🎯️targets/🧊️wgpu/⌨️scene-input/🦀️.rs`). It presses through the pointer lane, so every tool and snapping work. BIM never asks for it (no `keyboardCursor` meta record).
- **Delete BIM's `mod+arrow` / `mod+enter` cursor** (`B/🎮️commands/🧭️cursor-keys`, `run_cursor`, `nudge`, `place`). It is a second path that does not snap.
- Host changes are domain-neutral and opt-in by meta record. Other apps keep today's behaviour except: throttled speech, cursor held in world units.
- The shell (bim-browser) needs **no change**: React handlers run before the shell's `document` listener (`useShellKeydown`), and the shell ignores `defaultPrevented` events.

## 2. Interface (a) ↔ (b)
One meta layer record `{"role":"meta", "utility", "gesture"?, "gestureCycle"?, "keyboardCursor"}`:

```ts
type CanvasKeyboardCursorMetaV1 = {
  mode: "click" | "drag";
  finish: string | null;          // action: Enter again on the same point while `gesture`
  step?: { minimum: number };     // world units; present → lattice steps, absent → 8/40 px
  space?: "press" | "app";        // default "press"
  escape?: "finish" | "app";      // default "finish"; "app": while `gesture`, Escape is left to the app
  targets?: readonly { id: string; x: number; y: number }[]; // world, ordered; Tab candidates
  announcement?: string;          // already localized, "" = silent
};
```
App → host: that record. Host → app: only existing calls, `pointerDown(x, y, 0, shiftKey)`, `pointerMove(x, y)`, `pointerUp(x, y)` (canvas pixels) and `dispatch(finish)`. No new event, prop or command.

Host state: `{ x, y /* world */, down, cycle: { targets, index } | null }`.

```ts
canvasKeyboardCursorStepV1(meta: CanvasKeyboardCursorMetaV1 & { drafting: boolean },
  state: CanvasKeyboardCursorV1 | null,
  key: { key: string; shift: boolean; alt: boolean; repeat: boolean },
  view: { camera: { x: number; y: number; zoom: number }; size: readonly [number, number] }
): { cursor, calls: readonly ["down"|"move"|"up", number, number, boolean /* extend */][], finish: string | null, camera: { x, y } | null } | null   // null = leave the key to the app
```
Rust twin: `canvas_keyboard_step` with the same fields; its `shift: bool` becomes `CanvasKeyboardKey { key, shift, alt, repeat }`.

## 3. (a) Shared host
- **Focus**: only when the surface itself is the key target (as today). `aria-roledescription` / hint text stay with the host's surface label.
- **Show**: first arrow shows the cursor at the view centre, no step. It survives a utility change (drop the reset effect; release `down` only).
- **Steps**: `s` = smallest 1, 2, 5 × 10ⁿ ≥ 8 px / zoom, never below `minimum`. Shift `10·s`, Alt `s/10` (clamped). A step goes to the next lattice line (multiples of the stride from world 0,0) in that direction.
- **Visible cursor**: existing crosshair, redrawn on camera change. Leaving the view pans the camera instead of clamping.
- **Enter** = down + up (`drag`: press, then release). A second Enter at the same point with `gesture` dispatches `finish`.
- **Tab**: if `gestureCycle`, leave it to the shell (unchanged). Else with cursor shown and `targets.length > 0`: snapshot the list on the first Tab, move to the next entry, wrap. Any arrow drops the snapshot. Else native focus. Shift+Tab is always native.
- **Speech**: `announceV1(announcement)` only while the cursor is shown and the text changed. Trailing edge, at most one per 700 ms, older text dropped. After Enter or Tab: next text at once. Replaces today's `x, y` announcement when `announcement` is present (today's rounds metres to integers).

Files: `E/📐️Canvas2dHost/🎯️keyboard-cursor/🟦️.tsx`, `E/📐️Canvas2dHost/🟦️.tsx` (camera in, camera pan out), `…/🧪️tests/🎯️keyboard-cursor/🟦️.ts` and `…/🧫️fixtures/🎯️keyboard-cursor/🔣️.json`, wgpu `⌨️scene-input/🦀️.rs` and `E/🗣️Interpreter/🎯️targets/🧊️wgpu/🖱️scene-interaction/🦀️.rs` (`canvas_keyboard_key_at` passes modifiers and camera).

## 4. (b) BIM
- **Publish** on plan, section, sheet (not 3D): `mode:"click"` (`"drag"` for select on sheet viewports), `finish:"canvasCommitDraft"`, `space:"app"`, `escape:"app"`, `step.minimum` 0.001 (plan, section; metres) or 0.1 (sheet; mm). World y is down (model y = −y).
- **Snapping**: nothing new. `pointer_of` and the snap index see a normal pointer. The cursor keeps its raw lattice position, so a snap never traps it. Grid lines are snap targets; the step lattice is not the structural grid.
- **Probe**: on every move `settle` keeps `probe { under: element id, snap: SnapKind, measure: text }` in the window preview. `under` uses the same pick as select; `measure` is the text the pointer label shows.
- **Targets**: elements within 24 px of the cursor, ordered by (distance, id), each with a point where the pick returns that element. Elements with no such point are omitted.
- **Words** (labels in `B/🗣️terminology`): `{element}, {snap}, {measure}`, empty parts dropped; nothing there: `empty` / `leer`. EN `Wall W-1, endpoint, 4.00 m`; DE `Wand W-1, Endpunkt, 4,00 m`. Decimal separator by locale. Element name = the outliner's.
- **Space, typed values**: unchanged (entry line, `engagementInput`/`Submit`, Space = mirror). A typed point moves the tool, not the crosshair; the next arrow continues from the crosshair.

Files: `B/🧰️kit/🦀️.rs` (`keyboard_cursor_record`), `B/🎭️modes/✏️edit/🪟️windows/{🗺️plan,📐️section,📄️sheet}/🦀️.rs`, `B/🧵️gestures/🦀️.rs` (probe, targets; remove `run_cursor`, `nudge`, `place`, `Feed::Cursor`, the `mod+` bindings), `🧵️gestures/⌨️typed` docs, delete `B/🎮️commands/🧭️cursor-keys`, `B/🦀️.rs` and `📋️manifest` (command rows), `B/🗣️terminology` (words; drop the nine cursor labels).

## 5. Key conflicts (surface focused)
| Key | Today | Rule |
|---|---|---|
| arrows, Shift+arrows | unbound by BIM (shell bindings not audited) | cursor |
| Alt+Up / Alt+Down | `storeyUp` / `storeyDown` | cursor shown: fine step; hidden: storey. Escape hides |
| Alt+Left / Right | browser history | cursor shown: fine step, prevented |
| mod+arrows, mod+Enter | BIM cursor (collides with browser/macOS) | removed |
| Enter | `canvasCommitDraft` | cursor shown: click; repeat finishes. Hidden: unchanged |
| Space | `gestureMirror`; host: hold button | app (`space:"app"`) |
| Escape | `canvasEscape`, disarm; host: finish draft | gesture running: app. Else first hides the cursor, second disarms |
| Tab | `gestureNext` | `gestureCycle` wins; else targets; else focus. Shift+Tab leaves |
| Shift+Tab in entry line | `gesturePrevious` | unchanged (not the surface) |
| Backspace, Delete, letters, PageUp/Down, Alt+R/M/T, Shift+F10 | BIM / shell | unchanged |
| arrows in the outline listbox | listbox | unchanged (other target) |

## 6. Gesture fixture
`B/🧵️gestures/🧪️tests/🧫️fixtures/⌨️keyboard-cursor/🔣️.json`. The host tests (TS, Rust) check `keys → calls`; the BIM test replays `calls` and checks `result`. `calls` are generated once from the step function and cross-checked against an independent lattice computation in the test.

```json
{ "size": [800, 600], "camera": { "x": 0, "y": 0, "zoom": 100 }, "step": { "minimum": 0.001 },
  "model": "one storey, no elements",
  "cases": [
    { "name": "draw a wall", "utility": "wall",
      "keys": ["ArrowRight", "Enter", "Shift+ArrowRight*4", "Enter", "Enter"],
      "cursor": [4, 0], "result": { "walls": [{ "from": [0, 0], "to": [4, 0] }], "gesture": false } },
    { "name": "place a door", "utility": "door",
      "keys": ["Shift+ArrowLeft*2", "Enter"],
      "cursor": [2, 0], "result": { "doors": [{ "wall": 0, "centre": 2 }] } },
    { "name": "pick the door", "utility": "select",
      "keys": ["ArrowRight*5", "Tab", "Tab", "Enter"],
      "cursor": "on the door", "result": { "selected": ["door"], "mutations": 0,
        "announced": { "en": ["Wall", "Door"], "de": ["Wand", "Tür"] } } }
  ] }
```
Cases run in order on one model and keep the cursor. Also add host rows: lattice from an off-lattice start, zoom 1 and 1000, Alt clamp, edge pan, `space`/`escape` = app, Tab with `gestureCycle`, 20 repeats within 700 ms give one announcement.

## 7. Open checks
- The third case assumes a door under 1 m wide (targets: wall at distance 0, then door). Adjust the arrow count to the default family.
- wgpu: confirm `canvas_keyboard_key` runs before app keybindings and receives Alt and Tab.
- Screen reader behaviour is untested.
