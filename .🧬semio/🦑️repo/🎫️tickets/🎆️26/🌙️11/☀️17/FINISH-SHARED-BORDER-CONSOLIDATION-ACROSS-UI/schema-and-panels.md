# Shared editor panels, colour interaction and schema verification

## What changed

Desktop command and tool tabs and the mobile panel now keep the single tree search visible while the results scroll. A panel with multiple trees retains panel scrolling. Before the change, Chromium measured search moving up by 444 px for commands, 456 px for tools and 360 px on mobile after keyboard navigation to the end of 34 results.

The canvas now uses a flexible 24 rem basis in both scrollable and fixed layouts. The old minimum forced a 384 px canvas into a 340 px host. The fixture checks bounded hosts down to 220 px, intrinsic height when the parent supplies none, search and tab visibility, adjoining edges, keyboard navigation and duplicate scroll ranges. See rail.json and rail.test.ts for the actual host matrix and assertions.

The shared colour picker exposes validation on its trigger. The saturation area and hue strip use the same pointer ownership and cancellation logic. Losing capture, cancelling a pointer or blurring restores the starting session. A later release cannot commit the cancelled gesture. Recent choices are recorded on commit. Palette and model controls now use SharedBorderRow. gesture.json drives React Testing Library checks of the callback counts and restored colour.

The schema already carried the table header properties. Regenerating the TypeScript projection restored TableProps.rowHeaders and TableRowProps.header. fields.json covers those declarations and InputProps version 7. The checks compare versioned schema fields, generated declarations and the checked-in output. The second render was unchanged.

## Verification

- 7 UI contract checks passed with Ajv and the production renderer.
- 42 rail and catalogue checks passed, including Chromium.
- 25 tests passed under the renderer configuration in five selected files. These overlap the focused runs.
- 33 layout, panel, colour interaction and swatch checks passed.
- 900 editor tests passed across 44 files.
- TypeScript returned zero errors for the selected 1,244 sources in a program containing 8,234 files.

## Remaining verification

The normal repository generation target reported a sealed host implementation digest mismatch (reference e26a6880). The issue was reported through the repository blocker tool. The retained render-ui-contract.ts invokes the same schema renderer and generated-file writer through repo tools exec. This verifies the generated output independently of the failing orchestration route.

The wider goal remains open. This pass does not establish parity across every editor, device or native platform. The desktop and mobile measurements used Chromium viewport sizes. Native targets, full visual coverage and the normal generation route remain unverified. See [native editor targets](native-editor-targets.md) for the earlier native checks.
