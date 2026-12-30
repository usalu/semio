# Layer reorder shortcut audit

Raster declares `mod+shift+arrowdown` for the `lowerLayers` app command, and `mod+shift+arrowup` for `raiseLayers`. The shared chord matcher accepts either Meta or Control as `mod`, exactly one, with Shift. Tree roving rejects Meta-modified arrow keys and also rejects Control+Shift arrows, so it leaves this chord unhandled. The app shortcut focus guard yields modified chords from a tree row, but preserves them for editable text or composition.

These are app-level keybindings, handled by ShellHost document-transfer-ref rather than the separate command-definition shortcut handler. The app handler resolves the declared command address and routes the resulting command after gesture lanes; it also checks reserved chords, focus, active app, selection state and command ownership. The Arrange button succeeds with the same lowerLayers command, but that does not prove which of these conditions applied to the failed keyboard attempt. Selection alone does not establish keyboard event target or that the event reached this listener.

No implementation defect is established from the present evidence, so no change or speculative regression was made. On an independently coordinated browser run, record the active element and its ancestors, native key/code and modifiers, propagation/defaultPrevented at capture and document bubble, active app/focused window, the matched binding and command receipt. Preserve selected-row and tree-order witnesses and test Meta and Control separately. This isolates browser/DOM delivery, focus suppression, routing, and command execution without replacing the existing working Arrange acceptance.

## Optional packed test prepared

`site/raster-reorder-keyboard-gate.ts` uses the existing release gate’s empty-example setup, an independently encoded 8×8 PNG import, and its Artifact layer-tree helper. It asserts two distinct compositor IDs, selects the uniquely named imported top layer through the ARIA tree, verifies focus and selection before each key, and requires exact `[top,bottom]` order after Down and the original `[bottom,top]` after Up for both Control and Meta. It also checks focus and selection after the round trips. Failure diagnostics capture bounded key event phase, modifiers, target, focus, selection, notices and actual order. The neutral `site/raster-reorder-keyboard.fixture.json` states both key sequences.

`site/raster-release-browser.ts` only adds this case when `RASTER_REORDER_KEYBOARD=1`. For the preserved R12 proof, after the browser slot is available:

```sh
RASTER_REORDER_KEYBOARD=1 RASTER_SCENARIOS="^Keyboard layer reorder$" SEMIO_LANGUAGE=en repo tools exec --light bun -- ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/site/raster-release-browser.ts /Users/ueli/.l/raster-bundle/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/🗑️generated/poc-HEcjvR/site
```

The referenced R12 site existed at preparation time. Bun parsed the scenario and release driver and imported the gate (20261228T121150204Z-19390-d0jy1g); Sharp decoded the generated fixture as 8×8 PNG (20261228T121042758Z-11169-fxo5yf); the real live chord matcher accepted all four neutral modifier/direction combinations (20261228T121117951Z-15332-e5sge2). These are preparatory checks, not a packed browser result or a typecheck. No product, B, or browser was changed/run.

## Mounted RefState diagnostic and missing capture repair

The live `useDocumentTransferRefState` imported `captureShortcutDispatchV1`, while the live ledger exported neither that helper nor the `shortcutWindow` field already consumed by the dispatch funnel. The independent ledger fixture failed with the missing function (`20261228T162712744Z-87891-ktngut`). The restored helper snapshots the issuing program and window-mount tokens before deferred dispatch, respects an explicitly addressed window, and preserves a windowless issuance. The five focused capture cases pass (`20261228T163358114Z-98491-szfyey`).

A JSDOM diagnostic mounts the actual shared Tree and the actual RefState hook with the Raster shortcut corpus, source-derived `s.raster.raster@1/*#editor` app/controller ID and `raster-composite` window kind. Both Control and Meta with Shift+Up/Down reach the declared `raiseLayers`/`lowerLayers` app command, with the selected layer row retaining focus and the program/window mount captured (4/4, `20261228T163409973Z-98767-xkn4fi`). The app/session are minimal synthetic fixtures and the action boundary is mocked: this establishes the mounted host route, not native execution, actual resulting order, a typecheck, or a packed-browser proof. React Testing Library supplies the independent DOM/event check.

Production: `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts`. Tests: `🎯️input-ledger/🧪️tests/⌨️shortcut-owner/{🔣️.json,🟦️.ts}` and `🏛️ShellHost/🧪️tests/⌨️raster-reorder/🟦️.tsx`; ticket configs `shortcut-owner.vitest.config.ts` and `raster-reorder-refstate.vitest.config.ts`. B and Pages were untouched.
