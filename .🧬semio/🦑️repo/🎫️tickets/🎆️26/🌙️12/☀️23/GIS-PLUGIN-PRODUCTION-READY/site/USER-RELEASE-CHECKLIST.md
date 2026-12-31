# GIS user-facing release checklist

Evidence reviewed: `../shared/RELEASE-VERIFICATION.md`, `../shared/LOCAL-HANDOFF.md`, `../shared/FINAL-SCOPE.md`, `../mobile-language-audit.md`, `BROWSER-ACCEPTANCE-CURRENT.md`, `harness-save-state-update.md`, `MAP-SELECT-ALL.md` and `native-firefox-audit.md`. This is a coverage checklist, not a release verdict. Each result must identify the exact assembled candidate and browser. n3 and n4 share application bytes, but a rebuilt guest or renderer changes that relationship.

## Priority 1: retest observed failures on the corrected candidate

- [ ] Import the 4,000-point fixture, Select All, assert all 4,305 feature selections, a visible and responsive canvas, and Escape clearing the selection; save/reload and reconcile imported feature values. The n4 page saved but lost its canvas at selection; the selection-lane fixture passed, while Rust and end-to-end verification remain pending.
- [ ] On Terrain set an interior water level, focus each native range and number input, press arrows, and assert value and flood result change; also assert canvas keyboard navigation still works when the canvas itself owns focus. The IAB native control comparison passed, while n4 product controls did not; the OrbitControls correction requires a rebuilt candidate and retest.

## Priority 2: complete the main browser user journeys

- [ ] Run updated Chromium desktop acceptance on the exact candidate through the complete document lifecycle and Terrain section. Prior n3 run passed Map save/reload, Buffer/undo/redo and Viewer focus but stopped before document lifecycle and Terrain; the new library selectors are not a browser result. Verify create, import, reload, list exactly two, open original and delete the other.
- [ ] Run the shell phase for two-tab edits, writer loss, recovery and keyboard/panel behavior under an adequate separate grant. The prior replay was interrupted by memory pressure and is not a pass.
- [ ] Run Chromium offline matrix for Map and Terrain on the corrected candidate; assert library identity/count and imported content after reopen. IAB origin-disconnect reopened both n4 routes and retained a sculpted Terrain peak; that does not prove Chromium network-offline, Firefox, Stdio cache, or map geometry values. The revised offline harness assertions are not yet browser-verified.
- [ ] Run semantic Buffer/Undo export harness on the exact candidate. Existing count checks show a region was added and undone; the supplemental harness compares geometry and properties but does not validate buffer distance, per-feature completeness or redo.

## Priority 3: phone-sized and language interactions

- [ ] At 390 × 844, open and close a named control in each editor, verify its accessible name and unobscured target, and check a tap changes the intended state. Confirm pan and pinch by a camera/state outcome, not screenshot inequality alone. The older candidate passed 14 Chromium touch-emulation checks; physical device and corrected candidate remain unverified.
- [ ] Explicitly select English and German; verify document language and representative accessible names in landing, Map and Terrain, including after reload. Existing shell coverage checks selected German labels, not full bilingual persistence or announcement quality.
- [ ] Keyboard and screen-reader review of document library, panels, water controls and focus return; check visible focus and contrast in both languages. These are not established by DOM presence or desktop emulation.

## Platform and performance boundaries

- [ ] Run the native Firefox candidate smoke against exact assembled bytes, retaining separate channel and Stdio checks; its documented runner checks document identities/timestamps and offline reopen, not semantic feature contents.
- [ ] Test Safari app and physical phone touch if those platforms are to be claimed; prior WebKit engine and Chromium phone emulation are not those tests. Native WGPU and native Windows remain unverified.
- [ ] Measure agreed end-to-end startup, large import, interaction and reopen budgets on a stated host/load and candidate. The desktop script only logs ready time and the terrain microbench excludes the renderer and job runtime; neither is a passing performance gate.

No browser or build was launched for this checklist.
