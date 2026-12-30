# TypeScript errors of the block site, 28 December 2026

Input: `🗑️generated/tsc-host.log` (20:30), 91 errors. No full type-check was run here.

## The 56 shell errors

The log predates `🧰️framework/🔨️modules/🐚️shell/🤖️generated/🟦️.ts` (20:36). That file equals the copy of g1-m01 and contains the names spot-checked (`keybindingOverrides`, `operationRevealDelayMs`, `controlId`, `conflictId`). Not edited.

## The other 35, by cause

Paths are under `🧰️framework/`; `…` is `🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`.

| Cause | Errors | Resolution | Run-time effect |
| --- | --- | --- | --- |
| Generated manifest bindings stale (24 December) | 8: tree-windows 4, override-anchors 1, document-transfer-ref 2, handle-contract 1 | Regenerated (see below) | Type only |
| `🔍️WindowSearch` was old at 20:30, arrived 20:35 | 8: Window 6, mode-layout 2 | No edit | The old file ignored the extra `target`: focus could go to another shell's line, and the tool announcement was not linked. Gone |
| `revealScrollFocus` took one argument, callers passed two | 4: Command, ContextMenu, PanelTabBar 2 | Another writer gave it an optional `target` at 20:58 | Real bug: the active command row, submenu opener rows and the active tab were not scrolled into view |
| DXF export file newer than the log (20:31) | 4 | No edit | Type only in the current file |
| World3dHost | 2 | Already fixed by their owner, who was told | Missing outline `color` was visible; `ThreeCamera` import was type only |
| One side of an interface old here, unchanged locally | 5: shell-uri-documents 1, scope 2, download-negotiation 2 | Took the g1-m21 lines | See below |
| Code defects | 4: pending-picture, brand, input-views, Paint2d transform | Fixed here | See below |

### Taken from g1-m21

Each local file differed from the peer only in the lines in question.

- `…/🏛️ShellHost/🔶️core/🟦️.tsx` and `…/🗄️shell-uri-documents/🟦️.ts`: `browserReopening` replaces `folderReopening`. Real bug: `ShellHost` read `browserReopening`, core did not return it, so a local folder being reopened was never shown as pending.
- `…/📤️document-transfer-tabs/🔶️scope/🟦️.tsx`: keeps restored archive files through `keepRestoredArchiveFilesV1(source, signal, keep)` and passes the source to `keepImportedProgramV1`. Real bug: importing a program passed no blob source, and attachments were kept with arguments in the wrong places.
- `…/📨️program-invocation/download-negotiation.ts`: passes the narrowed command address. Type only.

### Fixed here

- `…/🛠️ShellHelpers/🫥️pending-picture/🟦️.tsx`: passes `handle.current` to `decodePendingPictureV1`. Real bug: the call threw, a `catch` swallowed it and no picture preview appeared.
- `…/🏛️ShellHost/🗂️local-documents/🟦️.tsx`: `openFile` may resolve to any value, which is ignored. Type only.
- `…/🗣️Interpreter/✍️input-views/🟦️.tsx`: the toggle draft discard button gets the `undo-2` icon its sibling uses. Cosmetic.
- `…/🖌️Paint2dHost/✍️editing/🔄️transform/🟦️.tsx`: narrows `punchedSubject`. Type only.

### Regenerated bindings

`🔨️modules/🛂️manifest/🤖️generated/🪪️manifest/🟦️.ts` is the header and the rows of `🧬️schema/📽️projection` concatenated. It was rendered from those local sources with a script (cargo was busy, so not through `repo run`). The result is byte-identical to the file on g1-m01.

## Scroll focus: concurrent writes, final state (21:16)

`📜️Scrollable/focus.ts` exports `revealScrollTarget(view, target)` and `revealScrollFocus(view)`; Command, ContextMenu and PanelTabBar call the former for an unfocused row or tab, Layout and Window the latter. Between 20:58 and 21:09 the files disagreed twice (another writer's optional-argument `focus.ts`; my restoring the callers to their earlier bytes was reverted by the replica as a stale write, blocker g1-m16-1183). g1-m01 and g1-m10 hold the same `focus.ts`; g1-m21 still holds the optional-argument form with two-argument callers.

## Tests

| Test | Result |
| --- | --- |
| retained-zip-negotiation | 4 pass |
| pending-picture | 11 pass |
| byte-files ownership | 4 pass |
| overflow-tabstop | 1 pass |
| tree-windows | 3 pass, 1 fail |
| `tsc` on the DXF export and the manifest bindings only | clean |
| parse of the eight edited or taken TypeScript files | clean |

The tree-windows failure is fixed, see below (4 pass).

## Unverified until the full check

- All 35 resolutions, apart from the narrow `tsc` above.
- New errors elsewhere from the regenerated bindings: `ArtifactKindSpec.name` became `label`, `AppDefinition.utilityGroups` is required, `IoEntryDescriptor` changed shape.
- Component tests under Vitest (they need the `repo test` policy, not run while cargo was busy) and the Chromium scroll-focus test (the Playwright browser is not installed).

## Follow-up 1: regional locales

Rule applied: a tag reads its language (`de-CH`, `de-AT` German, `en-GB` English); a language without texts reads both, never one picked for it and never a raw key. Helper: `localeLanguageV1` / `localizedLabelTextV1` in `🏛️ShellHost/📣️replay-refusal`.

g1-m21's `manifest.ts` was not taken: it answers a cell that lacks `de` with its English text, which the malformed-cell law forbids.

| Place | Before | Now |
| --- | --- | --- |
| `resolveManifestLabel` | `de-CH` or `fr`: empty, a utility group showed its id | language, else both |
| Locale lock at boot | `de-CH`, `fr`: locked to English | language; an unknown one locks nothing |
| `os.setLocale` command | any string stored | a shell language or nothing |
| `frozenLabelText` | `de-CH` threw | language, else both |
| Artifact kind choice | showed the kind id | language, else both |
| Fault sentences, `resolveWorld3dText` | unknown read English | both |
| Window fault, graphics fault, image export, media contract error, paint feedback, wgpu fault banner | regional tag read neither or both | language |
| Interrupted-run band | German or else English | the shell's locale |
| Colour hex field | named without its field | follows the field name |

Changed expectations, each because the old one stated a silent default: label-resolution case `unknown-locale`, boot lock `fr`, `resolveWorld3dText(_, "fr")`.

Unchanged and tested as they are, none reachable while the shell holds only `en` or `de`: `iconExportText` throws for an unknown language; `windowFaultTextV1` shows the diagnostic; the media contract error shows `framework.media.transport@1 · invalid-contract` (fixture shared with Rust); artifact creation progress renders nothing; the directory notice shows the tag. World3dHost files belong to agent a7fa790a12e07d636.

Rust guests (read only): block notices split the tag on `-` and `_`, so `de-CH` reads German. They stay silent for a language without texts and when no view state is given. `ViewModel.locale` is a two-value enum, so `de-CH` would not decode; the React shell no longer lets one in. The wgpu shell takes `SEMIO_LOCKED_LOCALE` unreduced (`resolve_locale_id`): not verified, not edited.

## Follow-up 2: editable controls, colour field

The names were right and the expectation was old: since 14:51 a colour row has a swatch named after the field and a hex field named `<field>: Hex colour` / `Hex-Farbwert`, two controls needing two names. The mixed `Füllung: Hex colour` came from the test rendering without a German shell. One real gap: inside a field, the hex input had no field name; `HexColourField` now takes `labelledBy`.

## Tests after the follow-ups

Run with `bun test`, with a jsdom preload where a DOM is needed, not under the Vitest runner.

| Test | Result |
| --- | --- |
| editable-controls | 142 pass, 0 fail |
| language-choice (now registered in the Vitest config) | 17 pass |
| gpu-unavailable | 19 pass |
| image export / retained zip / pending picture | 12 / 4 / 11 pass |
| world3d-modelling / rejection / command names / tree-windows | 11 / 5 / 6 / 4 pass |
| label-resolution fixture and boot locks (scratch harness) | pass |

## Frozen copy: the 7 remaining errors

| Errors | Cause | Done |
| --- | --- | --- |
| mode-windows 90, 109 | `route-and-chrome` in the copy was the older half; live received the matching one after the freeze | Copied it and `search-items` (passes `commandId`) into the copy. Users of the old pair: typing a mode tool's name in a window search found nothing, and windows with a command catalogue showed the plain search line |
| `s-dev-catalog-ts` | `🧊️freeze-source.py` drops `node_modules` symlinks, so all 329 workspace links were missing | `🧊️freeze-workspaces.py` restores them and their stores inside the copy |
| `framework-editor-rs`, `flow-core` | Engine packages are managed build outputs in the products root, which is empty in the copy; flow is not an engine of the Block site | Build agent: build surface, editor, graph from the copy. `flow-core` types stay absent (type only) |
| `framework_surface` lacks members | `🕸️bindings` is from 30 November; the host type is right (the Rust exports them). The managed release output of 27 December is also too old (`pickLayerAtScreenJson`) | Surface engine must be rebuilt from the copy |

Unverified: the type-check and Vite run on the copy. `⌨️tool-line` (arrived after the freeze) has 4 Escape cases failing under `bun test` against live; not examined.

## Release candidate: panel tab labels cut to one letter (29 December)

Cause: `PanelTabBar` capped every tab at `calc(100% - 4rem)` inline (in the committed source, not in the old site's build). The percentage resolved against the hint that shrink-wraps the tab, so a 76 px tab became 44 px, and the inline value overrode the 12rem class. Fixed: `max(2.75rem, min(12rem, calc(100cqi - 2 * room)))`. Also the document name item of the navbar now shrinks and ends in an ellipsis (it ran off a 375 px screen). Both in live and in the frozen copy.

Checked with `🧪️shell-chrome-probe.mjs` + `🧪️shell-tab-labels.mjs` on port 6311 with the new value set in the page: 1440 and 1280 px English and German widths equal the old site; at 1024 px the two navbar tabs are icon-only by the navbar's own rule below 1280 px. Not yet checked in a rebuilt site.

Other differences seen: the example picker shows `Example` and the title `Untitled` while the forest block is on screen (`bootsExampleV1` skips the example on a static site, its test says the website starts empty, but the guest's initial document is the forest); at 375 px the navbar has no room for brand, controls and document name together, and a change to live at 00:46 (brand cell `min-w-[5rem]`, not in the copy) would leave the name no width.

## Example name, narrow navbar, document name in the dialog (29 December)

Example name: the boot documents are unchanged (all three Block guests boot on `hexagonal-cut-concrete-forest-left`). The shell side changed: `bootsExampleV1` stopped static sites from loading an example (commit 5b95ae54f99), and loading was what set the picker's name. The Block site now declares `editors[].documentExample`; the shell names that example without loading it (no edit, no autosave, no `?example=` link), and restores the shown name after it reopens the last document. A website that declares nothing still starts empty and unnamed.

Narrow navbar: below 480 px the document name leaves the bar and is the first row of the compact menu (rename, full name in the label); below 360 px only the other language's button stays. The brand cell is `min-w-11` in live and copy: the 5rem of 00:46 overflows 375 px by 4 px even without the name. Measured on port 6311 by applying the same changes in the page: no overflow at 320 and 375 px, English and German, `3d` shown in full.

Dialog "Save this document first?": live already held a fix with its test (another writer, 00:53, `SupersedeGateV1.naming`); copied into the frozen copy. The bar's name is translated (`Unbenannt`).

Not fixed: after switching language, `ShellSiteNavigation` overwrites the page title with the site's, dropping the document name until it changes again.

Tests under `bun test` (jsdom preload): folded-document 6, empty-start 2, site 44, shell-wiring 8, language-choice 17, LanguageSwitch `.tsx` 5, local-documents list 12 of 13 (rename dialog case, component not touched). Failing and not from these edits: `LanguageSwitch/🟦️.test.ts` (expects the former select), `supersede/dialog.test.tsx` 6 cases on `data-shared-border-scroll` (its naming case passes). No rebuilt site checked yet.

## Failing tests settled before the release (29 December, 01:18)

| Failure | Verdict | Reason | Older than these edits |
| --- | --- | --- | --- |
| Save dialog, `data-shared-border-scroll` (6) | Test stale | The dialog was rewritten: the whole `DialogContent` scrolls instead of an inner row. On candidate A at 1440x900, 375x812 and 375x400 all three buttons are visible and uncovered (`🧪️shell-save-dialog.mjs 6311`, dialog raised by editing and switching the example) | g1-m21 holds the same component and test; g1-m07 holds the earlier component the test was written for |
| Save dialog, failure message (2, hidden behind the above) | Product | The rewrite announced a failed save as `status`; the earlier component used `alert`. Restored | g1-m21 and g1-m01 have `status` |
| Document list rename (1) | Neither: test harness | Bun's `FormData` cannot read a jsdom form; with jsdom's the list passes. Rename from the list works in candidate A (`🧪️shell-rename-from-list.mjs 6311`: bar, title and German label follow) | not applicable |
| Language switch (3) | Test stale | Expected a `select`; the committed component (9351e548c80) already had two buttons. Rewritten: group and button names, pressed state, locked, choice by pointer, Enter and Space, stored preference | g1-m21 holds the same test |
| Tab title lost on language switch | Product | `ShellSiteNavigation` retitled the page after the shell had; it now leaves a page titled with a document | component unchanged since 24 December, the shell title since 28 December; g1-m21 identical |

All suites touched pass under `bun test` with a jsdom preload; none ran under the Vitest runner. The product changes (`role="alert"`, tab title) are in live and the copy for site B; neither is verified in a built site yet.

## Site B (port 6312) and type reading (29 December, after 01:30)

Deviation: after switching to another example and reloading, the document comes back but the picker names the forest (3D confirmed by the artifact panel; 2D and 5D show the same picker). Cause: the document is restored by the local-folder autosave attach, not by startup recall, so the name restore never ran, and the boot naming filled the forest. After `No example` the reload also names the forest (document content not checked). Fixed in live only: the picker takes the recorded name whenever a document is remembered for the program, else the declared first document (`keptShownExampleV1`, `namedBootExampleV1`). For B2 copy `🏛️ShellHost/🖼️shown-example/🟦️.ts`, `🐚️Shell/🔒️boot-and-locks/🟦️.ts` (with its empty-start test) and `📋️panel-hosting/🔶️brand/🟦️.tsx`.

Not checked on site B: the picker after importing one's own document, and after its reload (my probe broke on the second file chooser; browser closed for the editing journey).

Type reading: imports and call arities of the 35 TypeScript files of the copy changed since 22:30 (1057 imports, 871 calls) show no missing export and no arity mismatch. This does not check object shapes or JSX props. Read by hand, three test files had type errors, fixed in live: `empty-start` passed `null` for an optional string; the list test's navigation lacked `recovery`; the folded-document test called `onSelect` without its event. `use-surface-brush.tsx` changed in the copy after site B was built.

## ⌨️tool-line, 5 failures (29 December)

The test is out of date; Escape behaves as specified. In every failing case the actions sent were right (the line clears, the next Escape ends the tool) and the focus stayed; the test then looked the line up as a `combobox`, which it no longer is once the ended tool offers no completions. `WindowSearch` gave the role unconditionally up to commit 5b95ae54f99 (28 December 03:27); the version of 20:35 gives it only where a popup exists, and g1-m21, g1-m07 and g1-m01 hold that component and the old test. The lookup now accepts either role and one case asserts the combobox is gone: 35 pass under `bun test`. Changed in live only.

Site C copy: `shown-example`, `boot-and-locks`, `brand` and three tests are in the frozen copy (identical to live).

## Panel tab does nothing in a 960x640 window (29 December)

Cause: 768 to 1023 px is the tablet device, whose CSS makes every drag grip 44 by 44 px (as on any touch device). The navbar tabs are icon-only there, so the middle of the tab is the grip, and `PanelTabButton` gave the grip `onClick={stopPropagation}`: the press reached neither the tab's handler nor the state, only the grip's tooltip showed. At 1100 px the grip is 12 px and the middle misses it. Footer tabs have the same fault on the part of the tab the grip covers. Phones are not affected (their tab bar has no grip).

Fix in `🧱️elements/🧭️PanelTabBar/🟦️.tsx` (live and frozen copy): the grip no longer swallows the click; a click that ends a real drag is ignored instead. Test `🧪️tests/🫳️grip-press`: 8 pass under `bun test`; with the previous component (loaded by a test-only plugin) the two grip presses fail. No browser check yet, at any width.

`🖼️Panel/🧪️tests/⌨️keyboard-open`: 1 pass, 3 fail, with and without this change. The focus moves to the panel's tab, not into the panel body as the test expects. Not examined further.

## Keyboard opening of a panel (29 December, 02:31)

The component was wrong. Its rule, written in the version of 28 December 03:27 and held by both tests (`keyboard-open`, `component/open.test.tsx`), is: Enter or Space moves the focus to the first control of the panel body, else to the panel's open tab; Escape inside closes it and returns the focus to the tab. The version of 18:04 moved the focus to the panel's own tab only, never to the body; its Escape also closed from the tab outside, and focus was not returned there. Changed in `🖼️Panel/⌨️keyboard-open/🟦️.ts` (live and frozen copy), no assertion changed: keyboard-open 4, open.test 3, grip-press 8 pass in one `bun test` run. Before: 3 of 4 and 2 of 3 failed. Not checked in a browser.

## One Escape closes a panel (29 December, after B3)

B3 findings (component tests green, browser not): the document-level Escape arbiter runs in the capture phase, and the running tool's keys, an open window pane (rank 0), the step back to the drawing (0.5) and the last opened panel (1) all came before the focused panel's own React key handler, which therefore often never ran. The phone's panel sheet had no keyboard handling at all.

Fix: the panel holding the focus registers with the arbiter ahead of all of these (`ESCAPE_RANK_FOCUSED_V1`), so it also keeps the key from the viewport's selection; an open menu, list or dialog, a search field with text, and a field marked `data-draft-dirty` still take the first Escape (the colour hex field now carries the mark). The phone sheet takes the focus when opened from the keyboard, closes on one Escape and returns the focus to its opener (`usePanelSheetKeyboardV1`).

Tests: `🖼️Panel/🧪️tests/⎋️shell-nesting` (desktop and phone inside competing claimants and a viewport key handler): 8 pass, 5 fail with the new handling switched off. keyboard-open, open.test and grip-press: 15 pass. The claimants are stand-ins registered at the real ranks, not the real Window and ShellHost; only a browser shows the whole shell. Layout's own tests need the Playwright browser and were not run.

## Phone sheet: Escape did nothing (site C, 375x812)

Cause: the shell built `mobilePanel` without `onVisibleChange` (`ShellHost/📋️panel-hosting/🔶️brand`). The sheet's Escape surface declines when it cannot close, so no starting point worked; pressing the open tab could not fold the sheet either. Runtime defect, not a type matter (the property is optional). Earlier component tests passed because they supplied the callback themselves.

Fix (live and frozen copy): `📋️panel-hosting/📱️sheet-visibility` supplies `visible` and `onVisibleChange`; the brand hook spreads it. Its test drives the real `Layout` with that wiring from the search box (empty, with text), a row button and a drawer tab: 4 pass; with the wiring removed, 4 fail. Registered in the Vitest config (live only). Not checked in a browser; no type-check run.

## Picker reads "Example" instead of the document's name

Cause: the navbar picker only knew example names; with no example selected it showed its placeholder. Now it shows the name of the document on screen (the one in the title and menu bar; "Untitled"/"Unbenannt" for the empty document, the shell's existing term), and a rename through the documents list makes the picker leave the example it showed. Live and frozen copy. NavbarExampleSelect cases: 14 pass, the 5 naming cases fail on the old component; shell-wiring 9 pass. Not covered: a rename through the document library of a document opened from an example keeps the example's name. No browser, no type-check.

### Follow-up: every rename path

One rule in `ShellHost/🪪️shown-document` over the name on screen (the value the title and menu bar use, fed by the local catalog and the browser library alike): the chosen example's name while the document is still named as when the example was chosen, else the document's own name; "Untitled"/"Unbenannt" counts as no own name, an empty library name shows as that. The earlier special case in the documents list's rename is removed. Test `🪪️shown-document/🧪️tests` (5 stories: rename, rename back, reload, language change): 5 pass, 2 fail with the previous rule. A document rename is a catalog or library write, not part of the document history, so there is no undo/redo of it; renaming back is covered. Fields edited in the inspector do not feed the document name.

## Import, New document, untitled names (open)

Not fixed. Read from source: the library's replace path (examples) stores the shown document and keeps the new content as a new entry; no import path purges an existing entry. Two risks remain unproven: (1) the reported state after import (one entry, "Untitled") fits the imported document never being stored as a library entry, so edits to it would be lost on reload; the failure was swallowed without a log, a warning is now logged. (2) `replaceShownDocumentV1` loads in place, without storing, when the shown program has no attached library entry, which is the state after such a failed keep. Also: an archive carrying the open document's own id opens under the same runtime key. Needed: one browser import with console warnings captured.

### Prepared fix (before the browser results)

- `📚️DocumentLibrary/📥️imported`: an import is stored as its own library entry (free name from the file name) before it is shown; a failed write or publication removes the entry and leaves the shown document. Test on the memory record store with equal internal id: 4 pass. The test targets the new module; the previous code showed first and stored afterwards.
- Unnamed documents are stored without a name in the documents list; `namedLocalDocumentsV1` supplies the word in the current language. Names already stored as "Unbenannt" stay.
- Open: cause seen in the browser unconfirmed; a failure after publication (attach) still leaves the stored entry without a writer; no name is read from inside the archive; no "Save as file" button (the imported file stays on disk).

## Site E loss (static store, folder autosave, not the browser library)

The import path changed above runs only with the browser library; site E does not use it. Fixed: a stored document that becomes the shown one writes the last-document pointer when its folder binding commits; opening File > Recent Documents enters every store record under this editor's folder that the list lacks (also earlier orphans; name "Untitled n", time = when first listed). Test of the two rules: 3 pass (new module, not run against site E; no reload through a real shell or IndexedDB). Open: why the list was empty even for the first document; size column; delete and export from the list; unsaved state after a failed library attach followed by an example switch.

## Root cause of the site E loss: the Block site was built without the browser library

`🌐️site/🔣️.json` declares `staticLocalStorage: true`, but the Block vite builder never passed `site` to `createFrameworkOsDevConfig`. Site E therefore has `VITE_S_DATA_DIR="/semio"` and no `VITE_S_BROWSER_STORE`: it ran the folder autosave (meant for a real data folder) against `semio-static-store`, next to a documents list and a pointer that are written elsewhere and later. Fix: the builder passes `site` (live and frozen), test in the Block variant's tests. The pointer/listing workaround added above is removed. Same omission likely in gis, stdio-ifc, bim, energy, raster variants (not touched).

Old path, for the record: pointer `semio.lastDocument.<plugin>/<app>` is written only by `useLastDocumentV1` when the focused program resolves to exactly one open entry with a folder binding (why that failed after import is not established). Recent Documents there reads the shell's local catalog, which only Save and program retirement write; autosave never lists the live document.

## Site settings reach the shell from the declaration

`distribution/🐚️shell-environment` builds the shell environment from the site declaration (`SEMIO_SITE_STATIC_LOCAL_STORAGE`, engines; added to the build inputs) and refuses an unrouted field; every schema property must have a route (test). Block's other declared settings were not lost: engines travel by environment, `documentExample`/names are embedded in the pages, the rest is the publisher's; the schema has no language, offline or update-worker field. Folder autosave is refused with a visible error in a static site without the library. Sites that declare no `staticLocalStorage` and will now show it: stdio-xlsx, stdio-dwg, wfc, layout, rewriting, lowpoly, flow (flow uses release assets, which exclude the flag).

### To check in the browser (read from source, not run)
1. First start: the shipped example is on the canvas and the picker names it; a static site does not load an example at boot, so it must be the born document.
2. Reload after switching example, importing, and renaming: same document, same name in title and picker. The picker's memory of the shipped example reads the folder pointer, which the library never writes: it may name the shipped example for another untitled document.
3. Two tabs on one document: second is read-only, take over works, no lost edit.
4. Storage blocked / private mode / full: a message, editing still possible, export works.
5. Example switch: the previous document is in the library with its edits; undo does not cross into it.
6. Kept view (camera, windows) after reload and after switching documents: restored at startup and import; example switch has no restore call.
7. Import and export: own entry, numbered name, survives reload; export reopens.
8. Library: open, rename (title and picker follow), delete with confirmation, export, time.
9. After a failed attach (warning "original not kept"): switching must ask before replacing.

## Coordinator decisions, after F1 (live and frozen; not in F1)

- stdio-xlsx, stdio-dwg, wfc, layout, rewriting, lowpoly declare `staticLocalStorage` (live only); a test requires it of every site without release assets. Flow stays (release assets: the local pack's manifest paths are written before the release prefix); reported as a blocker.
- Picker over the library: entries carry `origin` (the example they were born from; a rename drops it). Name and example come from the entry; nothing else is remembered there.
- Example switch: the previous document stays; a notice "“name” is kept" / "Back" reopens it. An untouched example (still has its origin, stored once, no edit) is removed.
- First start: no code change; the born document is taken to be `documentExample` (browser check). Kept view: the library's open path restores window configs; nothing changed. Undo after a switch: the new document has no history.
- Tests: previous + imported 9, picker rule and library cases + shell wiring 22, shell-environment 4 pass. `📚️library.test.ts`/store tests 6 of 7: one message-wording case fails, not from these changes. No type-check, no browser.

## Slow start under load (F1)

Cause read from source: the start watch reloaded after 30 s without the program's first answer (15 s for the picture), counting only store writes as edits; on "stuck" it lifted the opening gate although the message says nothing is written. Fix: bounds 180 s / 150 s / 180 s; never reload after any key or pointer press; a stalled, unchanged drawing keeps the gate until the answer and picture arrive, which also removes the message. Tests (5/35/120 s answers, with and without an edit; gate after a stall): 22 pass; with the old bounds the slow cases fail. Open: no worker heartbeat (bounds are still time); no "Export a copy" button (the message has Reload, previous copy, save stored file); why the start takes 36 s is not investigated; whether panels accept typing while the gate refuses is unchecked.

## Silent refusals while loading

Already there: command palette entries disabled with a reason, the cover's live status, dropped files kept and opened afterwards, held actions. Added: menu entries that change or load into the document (including Import) are disabled with "Document is still loading" / "Dokument lädt noch" (`document-switch/⛔️loading`, 3 tests). Open: toolbar tools are not disabled; no extra hint on a canvas click beyond the cover's status.

## Start-up (read, not measured)

Order: `semio-boot.js` installs the static routes, entry chunk, renderer boot and catalogue; the shard worker fetches the guest (35 MB gz, 2 parts) from the parts cache or network, joins and gunzips it as a stream into `compileStreaming` over a synthetic `Response`; instantiate; browser library (IndexedDB open, list, instance, load or born write, identity, window configs); shell binds; attach; first scene; renderer. The compiled module goes from worker to page by message and is shared, not recompiled. A synthetic `Response` gets no V8 code cache, so every visit and every reload compiles again; the early self-reload therefore threw a finished or running compile away.

| Change | Gain | Risk |
| --- | --- | --- |
| Serve the joined, decompressed core from Cache Storage and compile that response (code cache on second visit) | high on revisit | medium: needs ~150 MB storage, quota handling |
| Start the guest fetch/compile from the boot script, before the renderer boot | medium to high first visit | medium: boot order, double fetch if missed |
| Fetch the two parts in parallel | low to medium on slow links | low to medium: memory, ordering |
| Show the born picture before the library opens, attach after | medium | high: touches the never-lose-work gate |
| Check renderer wasm loads in parallel with the guest | unknown | low |

Nothing implemented: none is clearly safe before the times are measured.

## Root cause of the 2D self-reload (abc266c122d052623)

A board with `keepsView` registered as a camera and never answered, so the start watch waited for an answer that could not come (reload, then "stopped loading"). Fix: such a canvas does not register (`answersForCameraV1`), so the opening is not judged by a camera. Test (3 cases) passes. Consequence: a 2D opening is no longer marked as a proven version, so "open the last version that opened" is not offered from it.

## Review findings 1, 2, 3, 5, 7 (all confirmed in the source)

1. New and opened files went to the folder store: in library mode `keepProgramDocument` now keeps through the library only (`keepShownProgramV1`).
2. An edited example could be removed: leave order is quiesce, archive, store, then revision and change count (`documentChangeCountV1`); unknown keeps.
3. Lost claim: nothing is written to the taken entry; the present state becomes a new entry and it is said.
5. Fresh-history copy holds its byte files before the write.
7. A recovered read is told at start and on open; the unreadable newest checkpoint is marked and never pruned.
Tests: previous/review 6, imported and previous 11, start watch 27 pass; store tests 6 of 7 (known wording case). Not type-checked, not run in a browser.

## Watchdog follow-up
The attached document counts as the program's answer (every window kind, camera or not); hidden-tab time does not count. The `[TRACE] typed-operation slots` line is Rust in the guest (`plugin/reactor/runtime/ops/typed-operations/🦀️.rs:89`, `eprintln!`), not changed.

## Save state and the 45 s read-only overlay

- The top bar said "Saved" by default (no library entry, or no status yet, fell through to "saved"). `browserSaveTruthV1`: "Not saved yet" without an entry; otherwise the store's report, and the shell's own account only where the store has not reported. 5 cases pass. No "Try again" button and no export for a document without an entry (the existing export takes the previous document).
- "Your last saved view, read only" (3D): the library starts no folder opening, so the picture left only at its 45 s timeout. Changed in `World3dHost/🖼️last-picture` (a7fa790a12e07d636's area, told): real drawn windows hand over at once. Not confirmed against abc266c's log.

## Second review pass (B, C, D, gaps 2, 3, 7), all confirmed in the source

- B: a write owed by the persistence lane now makes the document unsaved (header and leave guard) until the store holds what was sent; a resumed (whole) load writes at once.
- C: the unclaimed copy and the fresh-history copy take their byte files from the archive (`keepBrowserByteFilesV1`).
- D: after publication a failed attach keeps the program shown, says "not kept" with a retry.
- Gaps: a quiesce that gave up refuses the switch and says why; `storePresentV1` throws without a claim; "kept" no longer follows "your copy was kept"; a failed damaged mark is ignored.
Tests: owed write 2, imported/previous/review 20, folder persistence law and shell wiring 17 pass. No type-check, no browser.

## F2: New on 3D/5D kept the example and said "could not be matched"

New built an empty archive by hand (`members: []`), stored it and merged it into a program still holding the old catalog member (`members-differ`). Now, with the library and an app with examples, New is the program's own switch to the empty example (`newDocumentBySwitchV1`), so previous-store, show, store, attach follow the switch's order. The recovery copy and banner are skipped where the document's change count is 0 (`recoverOnlyChangedV1`). Tests (child-member fixture) 3 pass. Not proven: that the switch empties the catalog; list/Back/import/duplicate/restore with child members were not separately checked; an edited document whose members differ still gets the recovery copy.

## F2: example switch hung, "save was not acknowledged" (my regression from review point B)

Cause, from source: the store worker keeps only the newest queued archive write (`store/👷️worker/📁️folder/✍️write` `queue.next`), so it confirms fewer writes than are sent; the owed-write accounting counted confirmations and stayed "owing" for good, which the close flow reads as unacknowledged. Now the confirmed bytes are compared with the last archive sent (lane or explicit save). Tests: 4 pass (skipped write, explicit save), folder persistence law 5 pass. Not reproduced or proven in a browser: F2 does not contain the fix. Not done: the close dialog still offers to discard; no "Try again / Save as file / Stay here".

### The unconfirmed-save dialog

One component (`ShellHost/🚪️close-guard`) serves both paths that show it: a person's close of a document and program retirement (switch, New, open, import). It now offers "Stay here" (focused, Escape), "Try again" (writes again and carries on once confirmed), "Save as file", and "Discard and continue" only after that file was saved; en and de. 2 component tests pass. Closing the browser tab or window shows the browser's own leave question, which a page cannot word or extend.

## Unreadable history stopped the store (3D/5D, found by af118c)

One function (`archiveByteFileLinesV1`) serves autosave, save, keep and copies: exact list, else everything listed this session plus the shown state's, never a failure; the store already keeps the union of references per entry, so nothing a fallback leaves out is cleaned up. Import takes the shown state's files where the history cannot be read; export says which list it carried. A write that fails or stays unconfirmed for 12 s shows "Not saved" with the reason. Tests: unreadable history 2, export 3, owed write 6, folder persistence 5 pass. Not yet proven in a browser (F5).

## Missing files and the session after a failed switch

A listed file that is not on the device no longer blocks a write (it stays named, said once; a restore stays strict). Export lists everything known, leaves out what is not here and names it. A switch from a program the library no longer holds keeps the shown state as its own entry, loads, and keeps the result, so the session stores again; where the shown state cannot be kept nothing is loaded and the person is told. Tests: that helper with each step forced to fail, export with a missing file, images with a missing file; all pass. Not covered by a forced-error test: store, close and attach inside the attached switch path (they end in restore/rebind, after which the unattached path applies). No browser run.

### Recovery at once

`switchShownV1` + `storeShownAgainV1`: a failed close, load, keep or attach stores what is on screen before the failure is passed on (back onto the old entry, else as its own "Recovered drawing" entry); if that fails too, pauses double from 1 s to 30 s while the page is open, and the header shows "Not saved" with "Try again" and "Save as file". A failed attach after New/open/import does the same. Tests force close, load, keep and attach: 16 pass (helpers; the shell wiring is not mounted). Not covered: open from the list (a064's `openInShell`). No type-check, no browser.

A failed open from the list now ends in `storeShownV1` too (added by a064a24f4ebfec078: reopen the twin, attach its program again, then an own entry); live and frozen.

## Browser proof on F5, and the leave guard

Switch at once: passes 3D and 5D. Times click to editable 1.1-2.2 s (load 3.7-5.8): old document closed 35-95 ms, new entry 470-790 ms, drawn 540-860 ms, archive stored 580-910 ms, header Saved 770-1110 ms, cover gone 1140-2165 ms; one fixed limit seen (`load.not-calm` 1000 ms, 5D plain). Full pass 1 in 3D: switch at 0/1/5 s, New (empty canvas), Back, list, duplicate, export, import (entry named after the file), reload all pass. 5D and passes 2-3 outstanding.
Leave guard: it read the folder-store state (`browserState`, `documentEdited`) and only attached entries, so an unstored library document never asked. The header component now drives it from the header's own state (`saveStateNameV1`, `leaveAsksV1`); test over all states, 12 pass. To be proven with a blocked store on F6.

## F6 proof

Leave guard with an artificially blocked store, 3D and 5D: reload, leave and close ask with the header at "saving" and "write-not-confirmed" (archive writes dropped; store puts refused after a switch); a stored document ("saved") reloads without a question. The states "unsaved", quota and unavailable were not induced in the browser (unit test only). One full 5D pass: switch at 0/1/5 s, New, Back, list, duplicate, export, import, reload all pass; export still reports the unreadable history (guest). Passes 2 and 3 are abc266c122d052623's final round.

## No save question where the library keeps documents

The replacement gate in library mode stores and confirms the shown document and goes on; the question (stay, try again, save as file) comes only when storing fails. An unnamed document reads "Untitled"/"Unbenannt" (browser-library name mapped at its source; close dialogs use the shown name). `🩹️empty-state-position.patch` applied to the frozen copy. Test: 3 pass. Other sites unchanged. Not yet type-checked or run in a browser (F7).

## "Not applied" after New

The pane's blur and lost capture (`hostEvent`, origin user) were refused during a switch. `automaticConsequenceV1` drops what the page sends by itself (host events, hover and leave, pointer moves without a button; list in the switch contract); press, drag, key, wheel, drop and paste keep the notice. 12 cases pass, the switch tests 44 pass. No window-resize or focus action of that kind was found beyond the listed ones. Not run in a browser.

## Two tabs (F8 browser proof, 3D, 5D, 2D)

Passes on F8: second tab ready in 1.6 s, read-only with notice and "Edit here"; taking over and back swaps the roles, the earlier editor becomes read-only; after closing the first tab "Edit here" lets the second edit; no edit lost. Fails on F8: every takeover adds a "Recovered drawing" entry (read-back merge refused right after opening: now kept apart only if a key or pointer was pressed since the opening), and the read-only tab keeps showing the old state (now reopens 1.5 s after the stored drawing stops changing). Both fixed after F8, unit tests pass, not yet proven in a browser.
