# Editor controls and keyboard ownership

This continues [the ownership work](editor-ownership.md) and [the overlay and search work](editor-overlays.md). The previous pass changed production files and yielded new regression evidence. This pass rechecked those paths against the shared tree.

## Ownership rules

| Input | Resolution |
| --- | --- |
| App or mode command | Resolve in the focused program and mode, independent of the action pane |
| Tool | Share one versioned register per running app instance and discard it on retirement |
| Utility | Require a mounted instance whose kind declares the utility. Repeated shortcuts leave it armed. Stamp the generation at input time |
| Window action | Require an action of the addressed instance. Show an English or German window-specific hint if unavailable |
| Escape during a gesture | Honor the target window, or the active pane for a browser-wide key. Preserve text input, composition, dialogs and keys already consumed |

The browser and native shortcut resolvers previously redirected unsupported local shortcuts to another mounted window. The browser could also prefer a hovered sibling. The chosen rule is strict instance ownership. A user must focus the appropriate pane to use one of its local shortcuts. App-wide operations belong in the command or tool declarations. The neutral fixtures and their independent checks now express this decision.

Repeated checks caught two inconsistencies in the shared tree. The tool register factory was missing while callers and tests still imported it. An empty utility roster exposed every app utility and duplicate references produced multiple cells. The factory is restored. The browser now follows the native resolver’s ordered, unique roster. Search uses the same window pane actions as the actions list, excluding History and internal tool and utility switches.

## Editor surfaces

- Ink formatting uses one wrapping toolbar with localized accessible names, a scrollable editing region and inline link entry. Focus moving inside the editor preserves the text range. Escape cancels link entry before the editing session. Table cells have unique IDs. Enter, Tab and Escape followed by blur finish exactly once.
- Media playback keys stay in the receiving window. A late playback failure from a previous owner cannot remove the replacement player. Switching windows resets the local trim range. Playback, seeking and range controls use shared rows.
- Icon rendering and media export share a status frame with a scrollable message area and a separate cancellation or retry cell. The icon renderer ignores stale completion and cancellation before its first frame.
- Canvas, 3D and terrain gesture listeners use one window ownership test. The terrain measurement form can still clear its own points. The shell and editor listeners share the editable and Escape-control rules.

## Verification

- The retained controls-check.cjs ran production components with React, Testing Library and JSDOM using isolated ports. It reproduced unwanted commits, stale playback, a leaked key, retained selection and missing status frames. It passed formatting, link cancellation and submission, one-shot table completion, playback ownership, media sliders and icon cancellation, retry and stale completion after the changes.
- The retained key-owners.cjs reproduced both marquee owners aborting on one keydown. All eight two-window cases passed after the change. The existing terrain-check.cjs passed with the shared owner function, including input and browser-wide Escape.
- The retained editor-check.cjs passed utility rosters, selection isolation, app register generations and retirement, hosted command and tool dispatch, nine utility shortcut cases, twelve window action chord cases and eight command and action routes. The search-check.cjs hook check reproduced the three unwanted palette entries and passed after switching to the pane resolver.
- TypeScript syntax passed for 29 changed source and test modules. The controls-types.cjs strict check covered the media, icon, activity and ink components with a limited dependency graph and a virtual UI export surface. It does not type check the full project. Tree-sitter parsed the changed Rust sources and the existing utility shortcut law. Native compilation and execution remain unverified.

The shell also used to scan all gesture probes, letting a drawing in an unrelated pane reserve Escape. The hosted keyboard check reproduced that failure and a second case where the event came from a sibling pane’s chrome. Six neutral cases now pass for focus, explicit surfaces, chrome and stale targets. The eight DOM cases additionally check target window IDs. The shell reads the entry, surface or containing window before using active focus and checks membership in the mounted layout. The Escape keeper checks the local probe and yields to controls and composition.

## Integration limits

The pre-existing imports of the DocumentLibrary shell and session modules and World3dHost rig/drawn could not be resolved locally. Both missing module groups were reported to repo. A peer directory request timed out without confirming the missing sources. Fleet run 20261227T044034533Z-18910-kb8tn9 exited with code 2 before executing the four requested suites because g1-m21 had no current replica cut. Later keyboard changes were outside that request. Full application testing, visual inspection of painted seams, and remaining editor and platform coverage are still open.

I cancelled the isolated Chromium layout check after 25 minutes in the repository memory queue (run 20261227T043339875Z-82828-l34e0u, exit 130). The browser never launched. Narrow-screen wrapping, coarse-pointer hit sizes, rendered borders and native keyboard formatting still need real browser verification. The retained controls-check.cjs script accepts --browser to run those checks. DOM event tests and the limited strict type check passed again after the routing changes.
