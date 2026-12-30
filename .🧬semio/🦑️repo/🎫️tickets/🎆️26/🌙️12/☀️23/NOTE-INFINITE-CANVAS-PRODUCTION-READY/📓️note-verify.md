# 📓️ note-verify (2026-12-24)

## The four undecided journeys (12-25, from reports, screenshots and code; no browser run)

| item | verdict | evidence |
|---|---|---|
| mobile: pan, pinch | test fault, corrected | the finger started on the Project board; the journey read the document camera, which the host does not update for its first local fit. Screenshots show the canvas zoomed in about 2x by the pinch |
| mobile: tap places nothing | product defect | insert menu, sticky note, tap on a checkbox: "Export as PDF" got ticked (1/3 to 2/3) and no note was placed. Preview controls `stopPropagation` on pointer down regardless of placing: `🖋️InkCanvasHost/🧩️ink-preview/🟦️.tsx`; `👆️ink-pointer/🟦️.ts:387` |
| keyboard: no visible focus | product defect | canvas focused by Tab has neither outline nor shadow; `🧲️ink-host-state/🟦️.ts:37` sets `outline-none` with no `focus-visible` style |
| keyboard: Delete and `?` dead after F10, Escape | probably product, one probe needed | the block stays selected, neither key reaches the canvas handler, which only acts when the canvas or a block holds focus; toolbar Escape calls `onLeave` (`🧰️ink-selection/🟦️.tsx:183`), yet focus seems not to be there. The journey now records where focus is |
| shape takes text | test fault, corrected | the shape field is multiline and commits with mod+Enter; the screenshot shows "Idea" committed on blur |
| offline-after-load | test infrastructure, repeat | empty console and no fault: the browser was closed from outside as the journey started |


## Journey table (state of 12-25, before the next guest)

Run everything on the next guest: `sh 🐍️full-run.sh` (6081; logs in `🗑️generated/verify/full/`; data-loss checks first, then large items, then the rest). Site = time of the `index.html` served when the journey ran.

| journey | result | site | cause of what fails | owner |
|---|---|---|---|---|
| first-visit | pass 13/13 | 23:57 copy | | |
| export-all-formats | pass 25/25 | 00:32 | (earlier: PDF refused, fixed) | |
| export-with-image | pass 9/9 | 00:32 | | |
| move | pass 6/6 | 00:32 | | |
| persistence-reload | pass 4/4 | 00:32 | | |
| close-right-after-edit | pass 4/4 | 00:32 | | |
| typing-before-arrival | pass 3/3 | 00:32 | (earlier: sample shown 0.6-0.8 s and typed words lost, fixed) | |
| two-tabs, reopen-quickly, corrupt-archive | pass 4/4, 11/11, 6/6 | 23:57 copy | | |
| undo-after-reload (one tab) | pass 3/3 | 00:53 | | |
| undo-two-tabs | not run | | known wrong: one actor id per device | editor lane |
| text-field-commit | not run | | | |
| confirm-dialogs | 8/10, no dropped effect | 01:01 | navbar Example: journey re-picked the selected entry (test, fixed); delete stored document: no second document existed (test, fixed) | test |
| large-text | 5/6 | 00:32 | one 100 KB paste refused (command wire cap), editor dead until reload | guest / native |
| large-assets | 3/8 | 00:32 | 1 MB drop refused; 24 pictures (~1.2 MB) do not reopen after reload: `archive parent pair must hold its content and its history` | storage agent |
| large-5000 | not finished | | | |
| refused-then-edit, large-single-items, photo-import, group-reorder, delete-all-big, new-and-emptied, import-and-reload, replace-keeps-everything | written, not run | | | |
| widgets (9 journeys), tables, find, math, pencil | pass | 23:57 copy | except shape text in widget-sticky-shape-frame (not analysed: test or product open) | open |
| inspector, text-styling | pass 9/9, 11/11 | 23:57 copy | | |
| german, no-default-language, dark-mode, unsupported-browser | pass | 23:57 copy | | |
| insert-every-kind | 35/36 | 23:57 copy | image becomes a file chip | guest (staged) |
| images | 0/3 | 23:57 copy | image tool, drop give `note.file`: the image widget has no `import` (`widgets/🖼️image/🦀️.rs`) | guest (staged) |
| import-every-type | 11/15 | 23:57 copy | png, jpeg, dxf become file chips; pasted URL becomes text, not bookmark | guest |
| clipboard | 1/6 | 23:57 copy | shell `preventDefault` on mod+c/x/v (`ShellHost/🔎️command-bar/🔸️command/🟦️.tsx:183`), no copy event | canvas lane (chords in 00:53 build, not re-run) |
| undo-redo | 26/33 | 23:57 copy | undo/redo exact; open: mod+D right after a toolbar click does nothing, group after mod+A refused; lock/draw steps partly test | canvas / guest / test |
| arrange | 9/12 | 23:57 copy | group of 3 blocks refused `mutation.too-large` | guest (fixed in next guest) |
| export-json-reimport | fail | 23:57 copy | no control opens a JSON note ("Import Document" takes the archive only) | product gap |
| mobile-touch | 6/10 | 23:57 copy | pan/tap/drag checks fail; not analysed, test or product open | open |
| keyboard-only | 7/10 | 23:57 copy | no visible focus on the canvas; Delete and `?` checks fail, not analysed | open |
| offline-after-load | crashed | 23:57 copy | browser closed under the run, to repeat | open |

Corrections: results before 23:57 that read the document through a stale React fiber (one edit behind) are withdrawn; the reader now walks the committed tree.


## Picture note does not reopen (12-25, site 00:32:50) - for the archive agent

- Repro: `SEMIO_PROBE_URL=http://127.0.0.1:6081/ node 🐍️journeys.mjs large-assets` (`🐍️journeys-large.mjs`). First a ~1 MB PNG drop (refused, `command wire exceeds its declared maximum`), reload, clear, 24 noise PNGs of ~49 KB dropped one by one (they become `note.file` widgets), one math insert, one undo, reload.
- After that reload: boot ends in a fault, "The folder was detached because its document was not loaded", console `plugin.document-load.incomplete: archive parent pair must hold its content and its history`. Edit and undo before the reload worked.
- **`🗑️generated/verify/large-assets/large.json` is STALE and does not describe this failure.** It is from an earlier run in which all four 1 MB drops were refused (0 blocks); the failing run stopped before writing it.
- What `storedRecords` measures, in any `large.json`: the byte length of each record of IndexedDB `semio.backbone`, object store `documents`, whose key does NOT start with `blob` (so blob records are not counted), taking `value.mirror.staged.archive`, else `value.archive`. Taken once, after the edit and its undo, when the digest had been unchanged for 1.5 s, just before the reload. Order follows the keys: `os.config.local-catalog`, then `autosave/...`. It says nothing about the state after the reload.
- Not yet measured: the autosave archive size of the 24-picture note. Whether the bytes survive the failed reload is not checked either.


## Built-site journey suite (12-24, newest; written, syntax checked, never run against the real site)

- Run (site served on 6081): `SEMIO_PROBE_URL=http://127.0.0.1:6081/ node 🐍️journeys.mjs [name…]`, `--list` for names, `soak` only when named (`SEMIO_SOAK_MINUTES`), `node 🐍️perf.mjs` (`SEMIO_PERF_BLOCKS`).
- Files: `🐍️journey-lib.mjs` (strict faults: console error, page error, failed or 4xx request, other host, visible notice), `🐍️journeys-shell.mjs`, `🐍️journeys-editing.mjs`, `🐍️export-checks.mjs`, `🐍️perf.mjs`.
- Proven today: `node 🐍️export-checks.mjs --self-test` all passed (pngjs, pdf.js, jsdom; repository svg, dxf, pdf); fault collection against a throwaway static page (404, console error, alert notice all failed the journey).
- Unproven until served: search entry labels (`Export…`, `Open…`), staged-argument controls, inspector row ids, find dialog, ids of preview regions.
- This supersedes the older rows below that name journeys "written from the canvas code".

### Product gaps read from the code (journeys assert them and are expected to fail)
- Find: the ink canvas never calls `setFindItems`, so mod+F lists nothing although the guest publishes `findItems`.
- Pencil colour and opacity: `setPencilColor`/`setPencilOpacity` have no control; a stroke can only be recoloured after drawing.
- Text: no headings, no lists (the text model has paragraphs of runs only), no strikethrough, code, text colour or highlight.
- Note title: no control renames the note (only blocks can be renamed).
- Connector: ends attach only through inspector selects, not by dragging on the canvas.
- Kanban: a column can only be added from the inspector.
- Export: no progress or cancellation.
- Not decided from the code: whether "Open file" accepts the exported JSON (`export-json-reimport` answers it); there is no other control for `loadDocumentJson`.


| feature | status | evidence |
|---|---|---|
| Browser baseline of the old state | skipped (coordinator): the tree has moved on | activate run stopped after 40 min in graph planning |
| Graph-free serve on 6080 | last run 12-23: stopped at the missing activation receipt; catalog override added since, not rerun | launch entry `note-react`, `🐍️serve-note-native.ts` |
| Guest component build | not run | `🔒️describe-note-held.sh`, now `--facet browser` (syntax checked only) |
| Graph-free activation receipt | written; `--plan` for note refuses the stale committed descriptor (host app channel 26), which `describe` rewrites; module digests, session and publish never run | `🐍️activate-note-native.ts` |
| Native tests | not run by me; note-guest runs them | stale `Cargo.lock` was refreshed by note-guest 22:18 |
| Journeys: boot, create, move, resize, rotate, undo, keyboard, clipboard, zoom, reload | written, never run; selectors may need fixes | `🐍️journeys.mjs`, `🐍️journey-lib.mjs` (asserts the guest document read from the canvas host) |
| Journeys (12-24): text, table, widgets, group, draw/erase, import, export | written from the canvas code, syntax checked, never run; wire field and button names unproven | `🐍️journeys.mjs` |
| Journeys: order, connect, math, image, German/English | not written | |
| Guest build | blocked 12-24: graph store full (6830/6144 MiB); PDF compile lane owns the repair | blockers `g1-m12-1265`, `g1-m12-1266` |
| Performance: 5,000 blocks, pan, zoom, 200-block drag, mounted blocks | written, never run | `🐍️perf.mjs` |
| Robustness: malformed documents, two windows, fast gestures, lost capture, 10 min memory | not written | |

## Commands, after note-guest's check is green
1. `sh 🔒️describe-note-held.sh describe` (`repo components describe note --profile prototype --facet browser` under the shared cargo lock).
2. `repo tools exec --light bun -- <ticket>/🐍️activate-note-native.ts` (after `📜️env.sh`): official stale-module verdicts, digests and `publishActivationReceipt`; catalog for note goes to the ticket `🗑️generated/catalog`, the shared generated catalog (scoped to stdio-pdf) is not touched.
3. Browser pane: `preview_start {name: "note-react"}`. macOS refuses `sh` from the pane, so the entry starts `repo` directly.
4. `repo tools exec --light bun -- <ticket>/🐍️journeys.mjs` and `.../🐍️perf.mjs` (not tried yet).

## Notes
- A fresh shell needs `SEMIO_MACHINE_STATE_DIRECTORY` (`📜️env.sh`), else `repo` fails in 9 ms (blocker `g1-m12-1262`).
- PDF `BUILD-HOLD` holds Rust source edits in the stdio/stdio-pdf closure, not builds.

## Site build (12-24)
- `repo tools exec --light node -- --max-old-space-size=2700 --experimental-transform-types <ticket>/🐍️build-note-site.ts build prototype|release`, then `publish` (needs green journeys against `python3 -m http.server 6081` on `🗑️generated/site`). Release also needs `describe` and `activate` with `release`.
- It now stops only at the missing playground session (written by activate after describe). Nothing built or copied yet.
- Fixed on the way: distribution layout refused engine and `node_modules` sources because this machine keeps them outside the checkout (`🚚️distribution/🧭️coordinate`, 1 unit test passing; other distribution tests not rerun).
- Open: the title is set by the script to "semio note"; `🌐️.html` says `lang="en"`; language choice, first screen and browser support (JSPI) unchecked.

