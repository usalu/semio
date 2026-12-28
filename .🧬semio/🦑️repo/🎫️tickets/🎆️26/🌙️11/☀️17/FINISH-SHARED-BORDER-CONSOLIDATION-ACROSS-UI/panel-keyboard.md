# Keyboard navigation and shared tree controls

## Editor behavior

- Nested panel tabs now share focus traversal with the generic Tabs component. Each nested strip exposes one sequential keyboard stop. Home, End and unmodified arrow keys move inside that strip. Reaching the selected tab again leaves it open. A deliberate press can still fold it. The top-level panel toggles stay individually reachable.
- Panel buttons, dropdown choices, tree disclosures and branch controls use ordinary button semantics. Grouped buttons default to ordinary presses while honoring explicit submit or reset requests. The original form test recorded two submissions from a tab click followed by Enter.
- Standard, property and sortable rows share a branch selector with three touching cells. Previous and next controls have localized English and German names. Branch switching is independent of folding. Standard, sortable and control-folder rows share a named disclosure with expanded state.
- Tree action replacement now returns focus to the surviving row, including a row with a negative tab index. Renaming and action replacement resolve duplicate authored identifiers within the originating tree. Regression cases cover two editors with the same identifiers.
- Updated tests to recognize section rows as tree items, target parent clicks precisely and check the number of item rows separately from the section header.

## Verification

The shared navigation fixture initially failed nine panel cases. The tree and form fixture initially failed ten cases. The duplicate-identifier and rename tests reproduced focus loss or redirection. The final runs passed.

- [UI test selection](vitest-keyboard.config.ts) passed 459 tests in 41 files. Chromium exercised nested keyboard traversal in compact panels at both anchors in English and German. It measured contiguous cell edges and equal heights and verified changes to the displayed branch. The label and form checks also used Testing Library and user-event.
- [Editor test selection](vitest-editor-rosters.config.ts) passed 771 tests in 41 files. A separate Bun run passed two ActionGroup spacing cases with 40 assertions.
- [TypeScript](panel-keyboard-types.cjs) reported zero errors across 20 selected sources. Test output included React act configuration warnings, duplicate Three.js imports and an unrecognized layers element.

## Coverage limits

These changes apply to the shared React components. The checks do not establish matching behavior for every plugin or native renderer. Other browser engines and the native platform matrix remain outstanding. See [compact geometry](compact-tabs.md) and [native verification](native-run-scope.md). The broader repository objective remains open.
