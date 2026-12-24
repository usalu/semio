# Arrange commands

State is appended per finished item; test results at the end.

## Code written (verification below)

- Modules under `✏️editor/🎮️commands`: `🧺️selection-scope`, `↔️nudge-selection`, `👯️duplicate-selection`, `📐️align-selection` (align and distribute), `🗂️order-selection` (now on `ReorderFrame.to_index`, adapted by the schema agent), `🚩️flag-selection`, `🗃️arrange-page`, `🔍️zoom-view`, `⏭️select-frame`.
- Wired: command rows, retained factory, args bridge, manifest (palette, labels EN/DE, chords), context menu, window transient `duplicateRun` (Rust and four schema files).
- Keys: arrows and shift+arrows nudge; mod+d duplicate; mod+] / mod+[ (also alt+up / alt+down) forward/backward, with shift front/back (alt+shift+arrows); mod+= (also mod+shift+=, Swiss German) mod+- mod+0 zoom. `selectNextFrame` / `selectPreviousFrame` have no chords: the accessibility agent binds them.
- Nudge repeats are one undo step per key repeat: app keybindings dispatch one-shot commands and no key-up, so nothing can commit a stream.
- Escape: the canvas gumball already cancels an open gesture in a window capture listener with `stopImmediatePropagation`; no code change.
- No toolbar or inspector control was added.
- Hub twin `🌎️hub/🧩️compositions/📏️layout/🧩️component/🔣️.json` is generated (describe of the built wasm component) and was not regenerated; it lacks the new commands.
- Fixture `📐️align-selection/🧪️tests/🔬️unit/🔣️.json`: 25 cases, `node 🔮️oracle.mjs` (three.js) 25/25.

## Close-out

Done (written and wired, never compiled): all listed commands, `selectNextFrame` / `selectPreviousFrame` included.

Open:
- No Rust compile or test has succeeded. Last attempt (test `-p …editor-commands --lib`) stopped before compiling: cargo failed to load workspace member `⚙️engine/📤️export/📦️packages/🦀️rust` (a file not touched here). Earlier attempts hit a missing stdio `graph-snapshot` manifest.
- Regenerate the hub twin `🔣️.json`.
- `selectNextFrame` / `selectPreviousFrame` need chords from the accessibility agent.
- Key repeat on nudge is not coalesced; no toolbar or inspector control.

Tests that matter:
- `🎮️commands/🧺️selection-scope/🧪️tests/🔬️unit` (nudge, order, flags, duplicate, pages, zoom, reading order, one-step inverse).
- `🎮️commands/📐️align-selection/🧪️tests/🔬️unit` (25-case fixture; the three.js oracle passed 25/25, the Rust side has not run).
- `✏️editor/🧪️tests/🔬️unit/🧺️arrangements.rs` (each command through the shell route undoes in one step).
- `🧪️cases.rs` command roster and wire-keyword laws.
