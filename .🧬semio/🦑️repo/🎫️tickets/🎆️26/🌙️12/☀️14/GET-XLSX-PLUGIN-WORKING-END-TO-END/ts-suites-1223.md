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
