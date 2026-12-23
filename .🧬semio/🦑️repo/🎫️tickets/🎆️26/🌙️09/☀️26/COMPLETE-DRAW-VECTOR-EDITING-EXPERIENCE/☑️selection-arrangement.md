# ☑️ Selection and arrangement

## Status

Failures and gaps first. Written, not run: no Rust and no TypeScript test of this package has passed or failed.

- Rust: not compiled (`repo cargo` refused: stale installed binary).
- TypeScript: local runs ended with exit 75 (capacity) or were stopped for the test hold; `repo fleet run test-file --on=any` was refused with `no-cut` (run `20261222T162435151Z-3855-a4dxl5`, blocker `g1-m10-680`).
- `paper` is declared in no `package.json` and is not installed. Other draw tests import it; this package now uses `three` (declared at the root) as its oracle.
- A bracket typed with Alt and without Command never matches a chord (AltGr+8/9 on German keyboards). So `mod+alt+[` / `mod+alt+]` work on macOS only; on Windows and Linux use ctrl+shift+[ / ].
- In a browser only the physical key code is known: on QWERTZ, Command+Alt+Y/Z with a composed symbol resolve to the US position. No bound chord uses them.
- Nothing was checked in a running editor.
- Only check done: the JSON fixtures and schemas of the touched folders parse.

## What a user can now do

- Select all (mod+a), deselect (mod+shift+a, escape), invert selection. Hidden and locked layers are excluded; no undo row.
- Flip horizontal/vertical (shift+h, shift+v), rotate left/right 90° around the common bounds, under parent transforms and shear, one undo step.
- Convert to path from the operation list.
- Lock (mod+shift+l), hide (mod+shift+h), unlock all (mod+alt+shift+l), show all (mod+alt+shift+h).
- With nothing selected the panel offers unlock all and show all below the artboard.
- Browser-safe alternatives: deselect mod+alt+a, front/back mod+alt+] and mod+alt+[.
- Group mod+g, ungroup mod+shift+g, duplicate mod+d, forward/backward mod+] and mod+[, front/back with shift.
- Tool letters V A N P R O L; ignored while a text surface has focus.

Operations are in the "Arrange Selection" command and the properties panel, labelled EN and DE. Copy, cut and paste already had bindings.

## Framework changes

- Keybindings can carry arguments (`keybinding_with_args`).
- `interaction_select_all` hook lets an editor bound select-all.
- React: utility shortcuts are dispatched (they were dropped before).
- Shell back/forward on mod+[ and mod+] yield to an app that binds them (React and wgpu).
- Shift+bracket chords match by key code (React) or `{`/`}` (wgpu).
- One chord-key rule for React and wgpu (`chordKeyV1` / `chord_key_v1`): with Command and Alt held, a composed symbol gives way to the letter, digit or bracket of the layout key, else the physical key. Shared fixture `🏛️ShellHost/🧪️tests/🧫️fixtures/⌨️chord-key/🔣️.json` (US, German, Swiss German).
- Native wgpu replaced every Alt-held key by the unmodified one, so AltGr/Option text typed digits instead of symbols; it now does that for Command+Alt only.
- wgpu: a utility chord now arms the utility (before, it only opened the argument form), in a window that offers it; a repeated letter keeps it armed (`resolve_utility_chord_v1`). Pointer clicks on the utility rail still toggle.

## Files

Under `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`:

- `🎮️commands/🎛️edit-selection/`: `🦀️.rs`, `🧬️schema/🔣️.json`, new `🎯️reach/` and `🔄️orient/` (Rust, TypeScript, fixtures, tests), `🧪️tests/🔬️unit/{🦀️.rs,🟦️.ts}`, `🧪️tests/🧫️fixtures/⌨️shortcuts/🔣️.json`
- `🛂️manifest/🦀️.rs`, `🗣️terminology/🦀️.rs`, `🖥️play-app/🦀️.rs`, `🕹️interaction/🦀️.rs`, `🧪️tests/🔬️unit/🧰️utility-laws/🦀️.rs`
- `📌️panels/🔍️properties/`: `🦀️.rs`, `🎬️actions/` (Rust, TypeScript, schema, fixture, test), `🧪️tests/🎛️selection/🦀️.rs` and its fixture

Framework:

- `🔌️plugin`: app builder (specs, keybinding builders, definition), declaration (surface builders, app and editor traits), editor app, interaction staging
- `📺️renderer/🧑‍🎨engine`: `⌨️keyboard-chords`, `ShellHost` (document-transfer-ref, window-scope, layout hotkeys and scope), wgpu window-actions-and-commands (docs, shell-actions, pointer pump-activation), wgpu tests `⌨️keybinding-route-laws` and `🌅️shell-tests-chrome-3`, fixtures `🧰️utility-shortcuts` (new), `🛠️tool-shortcuts`, `⌨️window-scope`, tests `🧰️utility-shortcuts` (new), `🛠️tool-shortcuts`, `⌨️window-scope`, react test config
- `🖱️ui/🔨️modules/🕹️control-keybinding-context/🟦️.tsx`

In the first round several shared files were edited with exact single-match replacement scripts; in the second round shared source files were edited with the Edit tool (scripts only for this package's fixtures and report, and appending wgpu tests).

Also changed: `🖱️ui/🖥️host/📡️event/🦀️.rs` and its `event-unit` test, winit app `🚀️native-winit-app`, wgpu `🎮️input-wire/🟦️.ts`, `⌨️keyboard-chords/🔤️chord-key/🟦️.ts` (new).

## To run

1. TypeScript: the four edit-selection and properties-actions tests, then `utility-shortcuts`, `tool-shortcuts`, `window-scope`.
2. Rust: ui host companion (`event-unit`), edit-selection commands companion, editor companion (`utility-laws`, inspector selection), plugin, wgpu shell crates and `shell-tests-chrome-3`.
