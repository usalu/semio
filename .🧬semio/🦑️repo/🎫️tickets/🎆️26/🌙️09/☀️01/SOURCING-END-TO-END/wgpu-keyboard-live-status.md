# WGPU Keyboard Live Status

The World3D renderer supplies a localized `::grid-keyboard-status` projection with a polite status role. Previously the mirror gave it only an accessible name, no text, and replaced it on every changed projection. Its existing notice test checked role, live attribute and accessible name but not a mounted text update. The separate browser-host status concerns startup/fallback rather than keyboard selection.

The mirror now retains each keyboard status outside the rebuilt projection, mounts it empty and updates its actual text on a later task. The node stays connected across changed projections, is retired when absent, and avoids writing the same text again. Its existing key, role, polite attribute and accessible name remain available to the browser smoke. Focus restoration remains exercised by the existing keyboard scope suite.

A neutral English/German fixture and third-party Testing Library role/name queries demonstrate the same node receives changed text, unrelated changed projections cause no repeated text mutation, and removal retires it. Before the fix both language tests failed on empty status text; afterward all 50 focused keyboard-scope tests passed. This is DOM evidence, not proof of spoken behavior in a particular browser/screen-reader combination. No browser service or full build was launched.
