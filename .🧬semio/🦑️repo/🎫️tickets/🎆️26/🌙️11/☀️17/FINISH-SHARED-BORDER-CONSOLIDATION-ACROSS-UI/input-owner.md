# Focused editor input and panel geometry

## Native shell

The input path uses the focused window to select a program. Tool shortcuts, Escape, tab activation, keyboard and touch hooks, menu commands, command categories and staged actions now consult that program. Dispatch carries the plugin and instance together when a controller ID alone could identify two apps. The shell still uses its primary session when there is no focused window. Undeclared namespaced guest IDs cannot fall back to the primary session.

The tool options cache belongs to one plugin instance. Changing owners clears its contents and refreshes the visible tools before publishing their panels. Window view projections omit utilities belonging to other windows and retired programs. Native utility hit IDs include the byte length and window ID. Each pane expands its own groups. The production renderer now advances past completed ancestor groups and the nested group test uses that renderer. The former test painter added gaps and followed a different traversal.

## Web panels and borders

Panel visibility controls announced selection. Suppressing active colour leaves an open tab selected. The shared panel width helper now applies a content-based width, a requested minimum capped at 45 percent of viewport width and a maximum of 90 percent. Navbar clearances further constrain both bounds. The existing fold policy remains in effect.

Two existing expectations conflicted about where nested tabs belong. I chose the clipping header so navigation remains fixed above or below scrolling content. The former body-placement test now checks the header, selected nested tab and absence of duplicate navigation in the body. A transient strip without a tree can still grow outside its box. The footer band already reserves one row. The scroller reserves only the remaining header depth. Slider readouts use the same keyboard focus border as other controls.

## Verification

- vitest-input-owner.config.ts passed 212 tests across 10 files. A shared JSON fixture exercises two instances sharing a controller, additional panes, disabled space mode and retired guest addresses. The browser test uses Lodash to compare the mounted owners with the fixture. The Rust test checks owner and shortcut resolution.
- vitest-input-panels.config.ts passed 259 tests across 22 files. This includes previously uncollected content-width and header-clipping cases, frame geometry, slider, focus, folding and shared border tests.
- vitest-pane-context.config.ts passed 381 tests across 7 files. The runs logged React act environment warnings, a multiple Three.js instance warning and an unrecognized layers tag in a test fixture.
- vitest-input-browser.config.ts passed a Playwright Chromium geometry check for all six anchors at 800 and 1280 CSS pixels wide. The test lays out rendered React markup with compiled project styles and passes Chromium rectangles through the production frame measurement and clearance functions. It checks hit testing, bounds and the first and last of 50 rows. Before the clearance fix the bottom six cases hid 29 pixels of the last row. This is an isolated layout check. The full application was not run.
- input-owner-parse.cjs parsed 48 Rust files with Tree-sitter and checked 92 call sites against 16 signatures. This checks syntax and argument counts only. The repository native test request for semio-renderer-wgpu-shell-tests-input-3 timed out after 300 seconds. A subsequent scheduler and session check found no matching job, grant or lease. Native compilation and execution remain unverified.
- The scoped TypeScript diagnostic run selected 1,157 sources in a 7,940-file program and reported 12 errors. Eight concern utilityGroups and repeatMerges in generated declarations. Four concern module-loader and plugin-lifecycle signatures or missing exports. No diagnostic identified an edited component from this pass.

## Remaining scope

The full goal remains open. Editor-specific behavior, native multi-instance transitions, the full command and utility catalogue, real application rendering and Windows, Linux and devcontainer checks still need verification. See pane-context.md for the preceding menu and grid checks.
