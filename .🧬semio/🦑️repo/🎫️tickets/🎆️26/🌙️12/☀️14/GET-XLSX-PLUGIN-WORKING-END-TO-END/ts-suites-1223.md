# TypeScript suites of the files the stage touches (2026-12-23, night)

Trees: `next` = `xlsx-next` as it was at about 21:00 (before the window-scope fixture and I18n fixes), `base` = the same tree with every staged file at its 19:28 live content, `live` = the live repository during the run. Listed: what fails with the stage and not on the base.

| suite | test | fails live too |
|---|---|---|
| engine | ⌨️ window scope > seeds one active window per mode layout and routes an app-wide chord to the window that owns its verb | no |
| engine | queries formula preview only for a changed draft | no |
| engine | transient notices announce by severity and name their close button > names the close button with its notice and closes once | no |
| engine | resolveFrameworkLayoutSeed — multi-pane default layouts > re-derives window titles from localized windowKind labels on locale/terminology switch | no |
| engine | framework renderer hosts > checks every file size before reading and emits the exact admitted bytes | no |
| engine | document close lifecycle > keeps the remembered folder when the person cancels detach during saving | no |
| engine | contributions push declaration > declares pageCount on every procedural app the shell pushes contributions to | no |
| engine | window-kind action scoping > declares procedural app-scoped verbs once and accepts them from every window kind | no |
| engine | window-kind action scoping > declares procedural example, selection and generation actions in their authored scopes | no |
| engine | ect dispatch (D2 DispatchAction, D3 RequestFileOpen.multiple, D5 RequestMediaFrames) > sampleMediaFrameTimestampsMs (D5): steps by sampleStride/fpsHint seconds, spread over the whole clip at maxFrames | no |
| engine | routePickedFileV1 with a package claim > refuses content that contradicts the name before anything is created | no |
| engine | Shell dialog origin > dispatches deferred actions and commands with their exact requested window | no |
| engine | shell runtime diagnostics switch > carries the armed switch into the worker realm on the worker url | no |
| engine | boot execution capabilities > keeps operational capabilities in their declared execution carrier | no |
| engine | refreshes Navigator and the remaining Composite when the base Composite closes | no |
| engine | 🎬️ MediaTransportHost lifecycle > validates the language-neutral bounded lifecycle | no |
| engine | shortcut overview > remaps one argument binding without touching its sibling, and hints follow each binding | no |
| engine | ⏯️ framework ToolRun panel > lists a live run as a Tasks-window task carrying the run's own Pause, Resume and Abort, and a terminal run as none | no |
| ui | Shell components > PanelChromeTabBar renders a width placeholder without tab chips while the panel is open | no |
| ui | UIDialog accessibility > stacks arguments and footer buttons as shared-border cells with no padding, margin or gap between framed siblings | no |
| ui | WindowChrome prominent title chip > scales the chip row from the title size through attribute-scoped rules only, with sharp corners and no shadow | no |
| os | folder archive restore > accepts a missing preflight after the watcher observes the same deletion | no |
| os | folder archive restore > attach, edit, reload and re-attach restores the head and the history rows, with no refused edit and no own-write echo | no |
| os | folder archive restore > restores a deleted folder archive after 204 when the held document is saved again | no |
| os | folder archive restore > restores a deleted folder archive after 404 when the held document is saved again | no |
| os | folder write acknowledgment > resumes-only-when-folder-bytes-match-again | no |
| os | ShardClient liveness watchdog (schema-owned timelines) > mirrors the schema-owned policy record in every consumer of it | no |
| os | ShardClient segmented-download transport > streams a 145 KB and a maximumTotalBytes-1 download through the generated worker and names each violated bound | no |
| files | gives the focus back to the cell when Escape leaves a control that a shortcut opened | no |
| files | leaves an Escape alone that the control used itself, and one from a control the person went to | no |
| files | ../../../../🧱️elements/🗣️Interpreter/🧪️tests/🗜️data-grid/🟦️.tsx | no |
| files | ../../../../🧱️elements/🗣️Interpreter/🧪️tests/🗺️grid-view/🟦️.tsx | no |
| files | ../../../../🧱️elements/🗣️Interpreter/🧪️tests/🧮️cell-grid/🟦️.tsx | no |

Also: `🛂️manifest/⌨️shortcuts/🧪️tests/🟦️.ts` (bun) fails only with the stage.

## Culprits (bisection of the staged files over the base, stage as `xlsx-next` runs it)

The "fails live too: no" of the table above holds only where the test file loads on live. Nine files fail to load on both live and the base, so their tests ran on `xlsx-next` only and nothing says whether our stage causes them: window-ids-and-layout-seed, media-export-and-natural-files, procedural-descriptors, command-categories-and-dispatch, dialog-origin, runtime-admission, embedded-mount, tool-run-panel (and the first lines of the table that repeat them). Live fails too: unknown.

| failing test | staged file | what differs | live fails |
|---|---|---|---|
| MediaTransportHost lifecycle; actor-transport "mirrors the schema-owned policy record" (and the 145 KB download) | `🎭️actor/📮️shard-client/📤️segmented-download/🟦️.ts` | `maximumTotalBytes` 32 MiB to 128 MiB (and more chunks); the tests and the record they mirror still say 32 MiB | no |
| UIDialog "shared-border cells" | `🖱️ui/🧱️elements/📨️UIDialog/🟦️.tsx` | the stage drops `role="group" aria-labelledby` from each argument row, which live has had since 8 December: looks like a lost live line, an accessibility loss | no |
| PanelChromeTabBar "width placeholder" | `📑️panel-chrome-tab-bar/🟦️.tsx` | the stage measures the parked width with a `ResizeObserver` instead of an effect; the old test expects the old moment | no |
| WindowChrome chip size | `🎨️styling/🖌️ui/🎨️.css` | the stage adds `--chip-row-height` and contrast steps (shell part A); the test forbids the former | no |
| package routing "content that contradicts the name" | `🏛️ShellHost/📂️picked-file-opening/🟦️.ts` | the stage refuses a mismatch only when the program was not chosen by extension; the test expects a refusal | no |
| editable-controls formula preview, host-accessibility close button, saved-state detach, mounted-window-fetch, ChromePanels remap, store worker folder restore | not isolated: each needs staged files from both halves of the set (partial sets also break imports) | | no |

Not real: the window-scope chord case (passes with the corrected fixture), the three "No test suite found" files and the two revealed-control cases of the directly run list (runner configuration).

## Fixes of 23 December, late evening (TypeScript only)

File list for `xlsx-next`: `~/.l/3f08/xlsx-work/fix-copy-list.txt`. Stage type check: 261 files, 0 new errors.

| Point | Cause | Fix |
|---|---|---|
| UIDialog | stage dropped `role="group"`, `aria-labelledby` | restored; the stage law against the group removed |
| 128 MiB | outstanding cap stayed at 8192 chunks, so a drain stopped at 32 MiB | 32768 chunks; reason written into the policy fixture; dependent fixtures updated |
| Package routing | any extension-claimed mismatch reached the reader | as live; the four workbook types pass through the package claim; laws for both |
| Tab bar width | stage moved the measurement | live's effect restored, `parked-width.test.tsx` dropped (no measured fault) |
| Chip size | coarse-pointer value declared among the additions | moved next to the token's definition, value `--layout-touch-min` |
| Saved-state detach | close waited one turn even with nothing typed | waits only when entries are held |
| Folder archive | with compare-and-append a deleted archive was never written again | written again as a new archive; law added; fake folders honour preconditions |
| Archive over 80 MiB | generic failure, retried for ever | code `folder-archive-too-large`, en and de, no retry (wgpu vocabulary not updated) |
| Formula preview, completions | tests predated the names query, the new label and `SUBTOTAL` | tests updated |
| Notice close button | stage describes the button by its notice | test updated |
| Shortcuts | `shell.json` still `mod+p` | `alt+q` |
| Mounted window fetch | `xlsx-next` older than the stage | copy the stage files |

Limits on the 128 MiB way: guest producer 128 MiB (refuses at construction with a notice), shard worker per chunk only, host drain and media lifecycle 32768 chunks, export download passes neither folder archive nor server.

Failing only against the base after the full run: none of this work. The same test names fail on a base tree with the artefact import repaired (window ids, media export, procedural descriptors 3, command categories, dialog origin, runtime admission, embedded mount, tool run panel). Live itself does not load nine files: `📐️Canvas2dHost/🖱️cursors/🟦️.ts` is missing. `MediaTransportHost` Chromium case: browser not installed. The media construction law fails on live too (`chunks.capacity()`).

### Follow-up: the reader's reason for unreadable workbooks

A name ending in `.xlsx`, `.xlsm`, `.xltx` or `.xltm` with content that is no claimed package goes to the workbook reader unless the bytes are positively another format (PDF, PNG, JPEG, GIF, gzip, RAR, 7z, a readable zip that is no claimed package). So encrypted files, old `.xls`, truncated zips, empty and unknown content get the reader's own notice. The list is data in `picked-file-opening/🔣️.json` (`readerExplains`). Laws: `claimed-format.ts`; 115 routing tests pass. `natural-scope` has two timeouts on the base tree and with the stage alike.

### Follow-up: two red laws of slice 1

- `no_chord_is_bound_twice`: `mod+a` is the grid's while the grid has the focus and the shell's `selectAll` elsewhere. `chords.json` names it under `gridBeforeShell`; the law now requires that exactly this shell action binds it, and that it does.
- `quick::history_edits_end_to_end`: the only insert-cell case was a number, so no truth value or kind change was accepted. Added committed cases `boolean-true`, `boolean-false` and `error-text` (`#N/A` text, retypable as an error), and a law that applies each, compares the committed document, reloads it (calamine as the outside reader) and undoes it. Not compiled here; copy list `~/.l/3f08/xlsx-work/fix-copy-list-slice1.txt`.

### Follow-up: `.xlsb`

A real `.xlsb` declares its main part by a `Default` for `bin`, not by an `Override`, so the routing saw no claimed part and refused it. A zip with `[Content_Types].xml` and a part under `xl/` (`readerExplains.packageFolders`) now reaches the workbook reader, under `.xlsb` and the four XML names; the reader then answers with its binary-workbook notice. Law rows in `claimed-format.json`; 115 routing tests pass, stage type check 0 new of 262 files. Copy list `~/.l/3f08/xlsx-work/fix-copy-list-xlsb.txt`.

## Findings of browser job 2117 (24 December)

| Finding | What was found | Change |
|---|---|---|
| `filter-apply` refused with `stdio.xlsx.data.range` | The first apply worked (saved file has the filter and the hidden rows, `SUBTOTAL` 70). A second `filter-apply` followed, after the panel had closed; with no panel state it was refused. The path sends only the sheet name; one cell inside the data is enough (current region). Why a second apply is dispatched is not established: the journey records no action log. | An apply without an open panel publishes nothing (law `an_apply_after_the_panel_closed_publishes_nothing`, not compiled). |
| Save File after a refused entry | Not silent for a person: save asks in en/de "These entries were not applied and would not be in the file: B3. Continue anyway?". Playwright dismisses such a dialog, which cancels the save. | No product change. The journey now accepts the dialog and asserts that it names `B3`. |
| "Table or range" named twice | The group of a dialog field carried the same `aria-labelledby` as its control. | The group keeps `role="group"` and has no name; the law "names every field once" is back (13 of 13 pass). |
| 403 while the Source tab loads | `framework_editor_bg.wasm` under the main checkout's `.cache`: the clone's `.cache/b/p/m` is a symlink to it, outside Vite's allow list (`repoRoot`). | Artefact of the served clone, no product change. A browser job needs that directory in the allow list or a real copy. |

Copy list: `~/.l/3f08/xlsx-work/fix-copy-list-2117.txt`.

### `history_edits_end_to_end`: the boolean kind stayed unproven

Skip reason: no boolean change was accepted, also for the committed boolean cases. Cause, not the fixtures: `time_travel_input_at` descended into an object's fields without looking at the variant, so `/value/value` of a cell always resolved to the first variant, the number; a truth value or a text could not be edited in history at all. The editor rows likewise listed every variant's fields. Both now resolve against the nested selector (law `a_member_union_resolves_its_inputs_against_its_active_variant`). Not compiled here. Still open: switching a nested selector only sets the kind and keeps the old value, so a kind change is accepted only between kinds with the same value shape. Copy list `~/.l/3f08/xlsx-work/fix-copy-list-union.txt`.
