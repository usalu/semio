# Viewport nudge arbitration

The 3D viewport capture handler could move a selected object on an arrow key even when the editor owned that chord, an ancestor had prevented the event, or an input method was composing. It intercepted the event before the editor shortcut could receive it. The capture handler now yields those events, while unclaimed arrow keys retain the existing nudge behavior. The editor binding lookup includes user overrides.

The language-neutral truth table is in the input-order test directory. The Vitest case also exercises the actual editor keybinding matcher with a bound ArrowRight and an empty binding set. The earlier red run failed because the arbitration did not exist; the final focused run passed 3 tests in 1 file. It exercises the arbitration and binding matcher, not a mounted viewport.

Command: `repo tools exec --light vitest -- run --config .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/GET-GL-TF-ARTIFACT-EDITOR-PRODUCTION-READY/nudge.vitest.ts`.

## Escape and context-menu ownership

The selection Escape keeper checks the native event for cancellation and composition and defers to active popups; it preserves unmodified Escape for clearing a selected object. The context-menu chord helper likewise excludes prevented, composing, and repeated events. No production change was needed for these branches.

The existing mounted World3dHost menu-key harness now runs six language-neutral ownership cases for composing, prevented, and ordinary Escape and ContextMenu key events. In jsdom with the Three.js scene seam, the ordinary cases clear selection or open the menu respectively and the protected cases do neither. The focused run passed 19 tests in one file using `repo tools exec --light vitest -- run --config .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/GET-GL-TF-ARTIFACT-EDITOR-PRODUCTION-READY/menu-key.vitest.ts`.

## Mounted arrow routing

The mounted host uses a real selected instance and mesh from the existing Three.js fixture. An unbound ArrowRight dispatches one translateSelection with the selected ID and delta [1, 0, 0]. A bound ArrowRight bubbles to a surrounding test owner using the actual binding matcher, without translation or camera dispatch. With no selection, an unbound arrow dispatches camera movement. This checks the production viewport capture and fallback; the surrounding owner is a test handler, not a mounted shell shortcut dispatcher. The focused menu-key run passed 22 tests in one file.
