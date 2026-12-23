# Keyboard access into panels, tool options and canvas, 2026-12-23

Patch: `keyboard-wgpu.patch` (`patch -p1`, 26 files). Closes G0 of `keyboard-gaps-2026-12-23.md`, natively and with a small React part. **No Rust was compiled or run. No TS typecheck or browser run.**

It does not depend on `keyboard-react-selection.patch`: the tests use fixture documents. Both dry-run clean on the live tree and share no file.

## G0, checked in code

Confirmed: the ring was chrome publication plus dock windows, and content got focus only by pointer, assistive technology or auto focus. Also found: Tab wrapped inside a focused surface; `Space` reached the shell only with a context menu or a focused select; arrows on a focused panel control could go to the 2D canvas under the window centre; a focused canvas swallowed every tool and app shortcut.

## Design (native follows React)

Shared table `🖱️ui/🔨️modules/⌨️keyboard-areas/🔣️.json` (schema beside it), read by Rust and the TS twin. Order is React's document order:

1. `navbar`
2. `panels`: per anchor (`ANCHORS` order) its tab buttons, then the active tab's body. **Inactive tabs such as "Image" are Tab stops of their own.**
3. `windows`: per dock window its chrome, its frame stop (React's `tabpanel`), content, tool options, actions, search, projection
4. `footer`

Navbar, footer and window chrome are told apart by control id, else by position relative to the dock canvas.

| Key | Behaviour |
| --- | --- |
| Tab / Shift+Tab | next or previous control, across areas; a dialog or focus-trapping popup keeps it inside |
| Arrows | stay with the focused group (tree, select, slider, stepper) |
| Enter, Space | operate the focused control; a number field keeps focus after Enter, as React's focus return does |
| Escape | popup, search text or canvas gesture first; then field → tree row → section header → panel tab → canvas. On the canvas it is the app's ladder; focus stays. A text or number draft is reverted by the same press that steps back |
| Letters on a focused plain button | nothing, as in React (before: native chrome buttons let tool keys through) |

**Canvas.** A focused paint-2d surface is offered every key first. It keeps Tab only while cycling transform handles or chips, and Escape only while it has something to cancel; to leave a transform press Escape, then Tab. Keys it does not take go to app and tool shortcuts.

**Visible focus and accessibility.** Controls use the retained keyboard ring; the shell adds a ring around a focused canvas and window frame. A focused frame publishes a `tabpanel` node with the window's localized title. No new text.

## Painting by keyboard

Arrows move a pixel cursor (1 px, 8 on repeat), Enter or Space stamps **one dab**, `+ - 0` zoom. **There is no dragged brush, pencil or eraser stroke from the keyboard**, in either host. Selection tools mark with Shift+arrows then Enter; the gradient takes two Enter presses; clone, heal and retouch can draw a straight segment.

Two differences existed and the patch removes them: native `Space` never reached the canvas; `[` and `]` stepped by 1/5/10/25/50 natively (app command) and by 1 px in React's canvas. The native focused canvas now steps by 1 px.

## React changes, and why

React was worse on Escape: from a field or row it blurred to the document body or closed the whole panel. Now:

- `panel-exclusivity` registers the step back (`keyboardStepBackV1`) as its own surface in the shared Escape arbiter, between window panes and app panels. A panel no longer closes on Escape while focus is inside it; it still does from the canvas.
- **One patch for both states.** The arbiter exists here; g1-m15's `registerEscapeKeeperV1` only adds a guard before all surfaces, and the patch edits none of their files. `keyboard-react-selection.patch` has no Escape code. Differences are in `note-escape-owner-2026-12-23.md`.
- `✏️Input` focuses its tree row after an Escape revert.
- Consequence: from inside a panel, Escape reaches the app's ladder (end tool, clear selection) only once focus is on the canvas.

## Tests

- **Journey** `🔬️wgpu-shell-input/⌨️keyboard-only-journey`: keyboard only. Tool shortcut, brush size, dab, layer selection, opacity, Escape back to the canvas, "Image" tab, undo. It asserts the actions the plugin would receive. The documents are fixtures, not the raster plugin, so it proves the shell path, not raster's rows. Verified by reading only.
- Ring order (`⌨️native-keyboard-ring`) and Tab leaving a surface (`⌨️widget-keyboard-laws`).
- TS `keyboard-areas/🧪️tests/🟦️.ts`: 5 pass with vitest from a temporary copy (schema, order, `user-event` Tab both ways, leaving a surface, Escape ladder on a jsdom DOM).
- `rustfmt --emit stdout` parses every patched Rust file.

## Other machines

Compared with g1-server, g1-m14, g1-m15 and g1-m10.

- **g1-m15 is newer** for `🪟️window-pane-exclusivity/🟦️.ts`, `framework-exports` and the React `📥️source` index: it adds `registerEscapeKeeperV1` (content keeps its own Escape). The patch does not touch those three files; after they arrive, check the canvas against that keeper.
- g1-m10 has an older `✏️Input`; g1-m14 has older copies of five native files.

## Other patches

`second-wave-mount.patch` shares `accessibility-and-pointer-dispatch`, events `🦀️.rs` and `paint2d`; `refusal.patch` and `unshareable-edits.patch` share `chrome-paint-and-navbar`. Two second-wave hunks in `paint2d` already fail on the live tree without this patch. Re-run the dry runs when the order of landing is known.

## Open

- Compile and run; no native window or browser mirror was tried.
- No test for the canvas and frame rings, the window accessibility node, `Space` routing, or the React wiring in `panel-exclusivity` and `✏️Input`.
- Inactive window tabs are Tab stops natively; React reaches them with arrows.
- Native Escape does not close a panel; React still does from the canvas.
- React returns to the canvas that last had focus, native to the active window's.
- Textarea and stepper elements in React still blur on Escape.
- An app palette command bound to `Tab` is matched before these keys.
- wgpu does not clear the pixel selection on an otherwise idle canvas Escape, as React does.
- The media transport slot's ring was not checked. Typing a space into a native text field looks broken before and after (not verified).
- Left behind: `🗑️generated/keyboard-areas-2` in the ticket (temporary test copy).
