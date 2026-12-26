# Sphere Diameter pointer selection

The browser diagnostic found that the folded Shape tool prompt rendered a visible Diameter button, but a normal mouse click repeatedly hit the focusable pane-host subtree. The button used the `window-tool-value` slot with `pointer-coarse:pointer-events-auto`. The prompt's overlay uses `pointer-events-none` and only restores pointer events to its inner prompt above the container's `@lg` breakpoint. A fine pointer in a narrower pane therefore ignored the button.

The React Window owner adds `pointer-events-auto` to the actual tool-value buttons. The transparent wrapper and the World3d host's focus, keyboard, and viewport handlers keep their previous behavior. The value buttons remain native buttons.

The Window DOM suite passed all 31 tests in repo run `20261226T161113145Z-87252-gxz6x1`. Its focused case checks the transparent wrapper, the interactive button class, keyboard focus, and delivery to the option handler. The browser fixture checks a real first viewport pick, the Diameter button's computed pointer events, its hit target, a trusted button click, and unchanged committed geometry. It passed JavaScript syntax checking in run `20261226T161025605Z-84628-ouaw51`. Browser verification of the rebuilt candidate remains separate.

The compact value buttons also surface the guest's pressed state through `aria-pressed`, the shared `data-state` convention, and the same active fill used by the window's action rail. The browser test now waits for Diameter to become selected and confirms Radius is unselected when present. Both Window suites passed all 39 tests in repo run `20261226T162841353Z-41774-numo11`, and the updated browser script passed syntax checking in `20261226T162841353Z-41773-cmt522`.

```sh
repo tools exec node -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/production/sphere-diameter-pointer-run.mjs' "$CANDIDATE_URL"
```
