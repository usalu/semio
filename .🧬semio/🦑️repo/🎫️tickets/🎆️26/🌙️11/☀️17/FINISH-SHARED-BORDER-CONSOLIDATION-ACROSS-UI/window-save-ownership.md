# Save status and document ownership

A window selects a program by plugin, app and instance. Document lookup accepts a single matching entry, optionally narrowed by document ID. The runtime lookup used to return the foreign app in the same-plugin, same-instance test. It now shares the window ownership predicate. The input funnel passes the target app through to that lookup.

The shell follows the focused program for document status, browser recovery, load progress and opening. A remote attachment may coexist with a workbook folder. Exactly one browser folder wins in either order. Multiple eligible destinations leave the target unresolved and the unload guard checks the individual save states. The library display uses the selected attachment. The shell still relies on the save worker's retries and browser recovery. The injected retry callback in the [control tests](window-controls.md) does not establish a production manual retry route.

Native sync owners and channels include app identity alongside plugin and instance. The previous folder, presence tool and pane marker check that owner before using channel data. The sync lifetime regression covers an otherwise identical owner from another app.

## History and panel labels

The native shell rereads its current history from the primary session. Command and action results now update that projection only for the matching plugin, app and instance. The time-travel cell follows the same rule. Save protection, media routing and cancellation also check app identity. This isolates the primary projection. It does not give each guest a separate native history projection.

The empty conflicts panel referenced a missing translation. The English and German entries now have both normal and beginner labels. The untranslated key was visible in the failing test before the schema and bundles were extended. The owned translation engine and i18next passed eight assertions after the change.

## Verification

- The language-neutral document and host history owner cases passed 45 assertions in Bun with SQLite. The browser document suite passed 22 tests and 271 assertions including seven attachment cases, both orders and SQLite destination selection.
- The [focused Vitest run](vitest-save-ownership.config.ts) passed 31 tests in four files. The wider selection passed 964 tests in 48 files. Some suites reported duplicate Three.js imports.
- The [renderer check](activation-types.cjs) reported zero errors in 1,257 selected sources from 8,274 files after the ownership cases, typed assertions and translation fixes. The consolidated browser suite also passed in Bun.
- The [Rust parser](native-search-parse.cjs) accepted 40 files. Two [geometry runs](window-controls.md) each passed 6,144 open anchors. The [linked navigation test](native-navigation.md) is compiling. The sync and history owner tests have not run in Rust.

## Remaining scope

Native compilation and interaction, multi-window history ownership, and visual and accessibility checks across the full editor and platform matrix remain open. The browser results cover selected suites only.
