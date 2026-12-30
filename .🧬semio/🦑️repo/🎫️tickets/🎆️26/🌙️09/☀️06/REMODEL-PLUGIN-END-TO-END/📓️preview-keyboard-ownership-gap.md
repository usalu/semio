# Preview keyboard ownership audit

The shared `🌐️World3dHost/⌨️keyboard/🟦️.ts` already defines arrow orbit, Shift+arrow pan and `+`/`-` zoom; `🌐️World3dHost/🟦️.tsx:375–403` exposes a focusable named group with keyboard shortcuts. The existing camera test compares against Three.js. Draw's `📐️Canvas2dHost/🟦️.tsx:76–84` likewise uses a focusable named surface and its shared keyboard cursor. No parallel preview UI is needed.

There is a source-visible shortcut ownership gap: `World3dHost/🟦️.tsx:380–391` captures arrow nudge for a selected instance before consulting editor bindings, although the following camera path at :393–405 explicitly checks `editorBindsKeyV1` and yields bound keys to the editor. It also checks selection presence but not `selection.interactive === false`, unlike pointer selection and manipulation guards at :425–432. Thus a rebound arrow can be intercepted as nudge, and a passive scene with a selected instance can enter the nudge path. This is a source-level finding, not a completed browser reproduction.

A focused regression cannot run against the current live source: `World3dHost/⌨️keyboard/🟦️.ts` imports `🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts`, which imports `../../../⌨️editor-input/🟦️.ts`. The resolved owner `🧑‍🎨engine/🧱️elements/⌨️editor-input/🟦️.ts` is absent. Twelve separate World3d, Canvas2d, terrain, map and shell files target that same taxonomy owner and request `editorOwnsEscape`, `editorCanvasOwnsKey`, `editorWindowOwnsEvent`, `ESCAPE_OWNER_SELECTOR` and `isEditableEventTarget`; the evidence does not support adjusting just one relative path. No directory with that name was found under live framework modules, OS products or plugins; the exact file is absent in pinned and frozen checkouts as well. A search of the renderer and shared UI found no definitions for the two symbols needed by keyboard chords.

The existing camera test fails at module resolution before executing its Three.js assertions:

```sh
repo tools exec --light bun -- test './🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🧭️keyboard-camera/🟦️.test.ts'
```

Once the genuine editor-input owner is recovered, the smallest behavioral change is to have the nudge capture honor the same current app/user binding check as camera navigation and the existing interaction flag, with real keyboard-event regression cases for selected/unselected, passive, bound, unbound and overridden chords. Verify that editor dispatch receives yielded events and ordinary unbound selected arrows still nudge; validate against a real DOM implementation and then the actual shared World3d host. No source modification or substitute implementation was made. The previously missing component-preview path now exists live, but its ownership and full renderer closure were not assessed in this audit.

## Live follow-through

The live capture did intercept configured selected-arrow chords and did not check passive selections. It now calls `worldNudgeKeyV1`, which uses the existing override-aware `editorBindsKeyV1` and requires an interactive selection before creating a nudge. An unclaimed chord continues to the existing camera handler, while a configured chord continues to the editor. The original component-selection, modifier, nudge-burst and camera behavior remains.

Two real import defects were corrected using their existing authored owners: the labels barrel's missing `🗺️manifest.ts` now points at the existing `🗺️manifest-label/🟦️.ts` resolver, and the shared editor-input owner now exports the exact control selector previously inline in the verified retained keyboard-chords implementation. The actual component test was initially blocked by two identical `windowUtilityBarOpensAtStartV1` definitions in the window-pane owner; only the redundant second binding was removed.

The neutral schema vectors run real JSDOM `KeyboardEvent` capture/bubble routing through the production decision and binding helpers, with AJV and an independent SQLite owner oracle. They cover selected, passive, unselected, component-selected, bound and rebound chords, modified arrows, descendants, and zoom. Together with the extracted control-selector checks and existing Three.js camera oracle, Bun passed 4 tests and 105 assertions. A separate Vitest/JSDOM test mounted the actual `World3dHost` and passed for editor-bound arrow propagation, unbound selected nudge, and passive selection; WebGL and terrain rendering were isolated in that test. No native build or sealed release source was changed.
