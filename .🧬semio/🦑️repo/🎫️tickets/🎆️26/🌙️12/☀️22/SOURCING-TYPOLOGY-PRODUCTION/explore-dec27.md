# 🔭 Exploration as a first-time architect, 27 December (`explore`)

Site `http://127.0.0.1:6391/` (build of 26 Dec 17:01), Playwright Chromium through `explore-driver-dec27.ts`. Screenshots: `🗑️generated/explore/`.

## 1. One click on `+` curates two (critical, fixed in source, not compiled)

- Reproduced: 8 clicks on row 1 gave 9 or 10; one click on row 2 gave 2. A single slow click alone always gave 1 (14 fresh profiles): it needs a second command (or hover pass) committing while the first is still being acknowledged.
- Shell log with the bundle instrumented: the operation completes (or its dispatch throws) with `interactive-job.stale`, "typed-operation pending publication rejected a stale immutable document root", and the dispatcher reruns it (`program-dispatch`, `OVERTAKEN_RETRY_LIMIT_V1`).
- Proof the refusal is false: the same bundle with the rerun disabled counted exactly 8 of 8 clicks in 4 of 4 runs while 2 to 5 of them were reported stale. Each "stale" command had already committed.
- Cause: `typed-operation-unit/🦀️.rs` compares the operation's captured root with the live root on every unit, also after its own edit committed; the next commit then "supersedes" a finished edit. The uncommitted `outlives_document_edit` rebase (another worker, newer than the build) covers the common case only.
- Fix: a publication whose document edit committed always follows the newer root. Law `a_committed_curation_click_overtaken_by_the_next_one_is_never_reported_stale` (curation editor app tests) with `command-overtaking.json`. Not compiled or run.
- Left open: a command with window-config mutations after a committed document edit can still end stale through `stale_window_config`.

Evidence detail (instrumented shell bundle, one run): 10 sends of `curationSetCount` for row 1 (8 clicks plus 2 reruns) ended at count 10; a single click on row 2 ended at 2. The stale text also arrives thrown from the dispatch itself; when that error is not recognised the person sees "The document changed while this action was being applied" for an edit that did happen.
Both source edits were made before the coordinator's merge notice; nothing was edited afterwards. Still present at the end of this session.

## 2. Grid frames few objects small (open, proposal; not edited because of the merge)

- Seen: 2 beams span about 150 of 400 px; 3 columns are 90 px high in a 900 px pane; on the phone one beam is a quarter of the width.
- Cause: `🧬️schema/🧾️domain/🖼️picture/🔢️grid-scene/🦀️.rs` `grid_bounds` frames whole 2 m cells, one cell (2 m) high, plus the copy line, not what is drawn; `world3dFrameDistanceForRadius` then fits the sphere of that box with margin 1.25 (`fit_json` `FIT_PADDING`).
- Fix: `grid_bounds` unions, per row, `anchor + grid_scale(kind) * bounds(kind)`, plus the line offset of the last copy along y; `grid_fit` unchanged. For three thin columns the radius roughly halves. Test: a language-neutral case in `🔢️grid-scene/🧪️tests` (kind bounds, counts, expected box), cross-checked by the boxes of the exported GLB nodes. `grid_fit` also refits only when the number of kinds changes, so a line that grows from 1 to 30 copies leaves the frame: add the longest line length (in steps of powers of two) to the fit subject.

## 3. Other defects (not fixed)

| # | Severity | What | Where to look |
|---|---|---|---|
| 3 | high | Opening the Artifact panel (1600x1000) pushes the Pool window's content below the panel: the stock table disappears until the panel is closed (`30-artifact.png`). | OS shell panel layout |
| 4 | high | The first edits after start take 0.5 to 5.5 s to show; nothing marks the click as received, so a person clicks again. | boot, publication latency; per-control pending state |
| 5 | high | History shows internal identifiers: `Change "length" of "wood-beams-gl24h-100x400"`; German has `Set Locale`; rows like Switch Panel Tab, Toggle Panel, Activate Window bury the edits (`21-history.png`, `25-de-history.png`). | mutation labels (`🧬️schema/🧬️mutations/*/🔣️.json`, localized `displayName`), history filter default |
| 6 | medium | At 1280x800 the Pool cuts Dimensions, Mass, Typology and Module; Curated headers break (`An-zahl`, `Mas-se`) and its Actions column is cut; its empty hint is clipped at every desktop size; Details shows two value lines. | default layout ratios, column priorities |
| 7 | medium | Typing 99 where 3 are available sets 3 with no message. | `curationSetCount` clamp |
| 8 | medium | A closed window can only be brought back by dragging it from Display; clicking it does nothing, and there is no keyboard way. | Display panel window templates |
| 9 | medium | Save or open the document as a file: no such action found (Artifact panel, Command, context menu). Only CSV and GLB leave the browser, so clearing site data loses everything. | document export on static sites |
| 10 | medium | Phone: window tabs are unlabeled icons each with Close and drag handle (22 px, easy to close by mistake); about 3 rows of stock visible; the "Grid: updated" banner covers Details and Curated content; Panel opens a blank sheet until a tab is picked. | shell mobile layout |
| 11 | low | Settings shows `Controller: s.sourcing.curation@1/*#editor`, App id, merge policy, reveal delay: developer content. | General settings |
| 12 | low | Empty result shows two "Clear filters" buttons plus "No object matches" plus "No data". "165 more typologies: choose a module under More filters" reads as an error. "Only available"/"Only curated" show a check mark whether on or off. | pool filters |
| 13 | low | "Discard local changes and reopen the example" is a permanent strip under the status bar that appears after the first edit, moving the whole layout by 20 px; destructive and one click. | shell footer |
| 14 | low | Introduction step 4 (export, photos) sits at the top left and points at nothing. | introduction anchors |
| 15 | low | Sticky window chips ("Actions") cover the object's name when Details is scrolled. | window chrome |

The `yieldDrop` warning belongs to agent `issues` and was not touched.

## 4. Checked and working

Introduction: the pool is clickable while it shows; Next, Enter, Escape, Skip work; dismissed state survives reload. Search (English and German words, several terms, empty state), sort by header (shared with Curated), Only curated. Curating by button, typing, drag to Curated, keyboard (arrows move focus, Space selects, `a` curates). Details edit with range message, preview follows, undo and redo about 0.4 s. CSV export (stock and curated), GLB export, CSV import with a clear message for a wrong, empty or binary file and a correct row added. German switch 0.3 s, dark theme, reload keeps document, language, theme and window layout; offline reload works (11 s) and edits offline work. Maximise and unmaximise, close. No console errors in any run (warnings: unused preload, WebGL ReadPixels stall, refused inputs).

Not covered: column filters under More filters, restock, representations and photo attachment, window dragging between docks beyond the reopen, 1280x800 light, phone in German.

## 5. Missing, ranked by value to an architect

1. Save and open a project file (and share it).
2. A printable list: PDF or spreadsheet of the curated parts with pictures, dimensions, mass, condition and source.
3. Source of each part: supplier or donor building, location, contact, price, pick-up date; filter by distance and date.
4. Fit search: "length at least 4.2 m, section at least 100 x 200" directly above the table, and side-by-side comparison.
5. Several curated lists (per project or storey) with a required quantity and what is still missing.
6. CO2 saved and mass totals per material for the curated list.
7. Feedback on every click (pending state) and notices that name what changed.
8. A help page with shortcuts and the meaning of Curated, Availability and Restock.

## 6. Fixes in S26 (`/Users/ueli/t/s26`), second round

Nothing was compiled by cargo and nothing was seen in a browser: no build contains these changes. The edits of section 1 in the shared tree are superseded by these.

| # | Change | Test |
|---|---|---|
| 1 | Double count: a publication that committed a lane and writes no more to the document follows the newer root; one that must still be cancelled ends `interactive-job.cancelled`, never `stale`, so no caller gives it again. | Rust law in the curation editor tests with `command-overtaking.json` (not run) |
| 2 | Grid frames what is drawn (`framed_bounds`), refits when kinds change or the longest line doubles. | fixture, three.js cross-check passes; Rust law not run |
| 3 | A chrome row that a tall side panel pushes into the lower half of a window no longer pads the content out of view (`windowTopClearancePx`). | fixture, passes |
| 6 | Default layout: two columns 58/42, pool over curated, preview beside grid over details. | Rust law not run. Column widths unchanged: judged from the 1600 px screenshot, unmeasured at 1280 |
| 8 | Clicking or pressing Enter on a window kind in Display shows it: the window already in the layout, else a new one at the right. | vitest and layout fixture pass |
| 9 | Open File and Save File are buttons in the navbar. | fixture passes; the navbar itself is only type-checked |
| 12 | One "Clear filters"; unpressed "Only …" switches show an empty square; reworded typology hint. | Rust laws updated, not run |
| 13 | The reset-to-example strip is now a navbar button that asks first; no layout jump. Ids unchanged for the journeys. | vitest band test passes |
| 14 | Introduction step 4 says the export appears once parts are listed. Anchor unchanged. | none |

Test runs after S26 got its own `node_modules`: `bun test` 15 pass; vitest (settings and marketplace tabs, spawned program session, ChromePanels, band, host accessibility, plugin runtime) 303 pass; `tsc -p` of the React renderer package reports no error in a changed file (errors elsewhere exist); `rustfmt` parses the changed Rust files.

### Changed files
- changed `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs`
- changed `✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧬️app/🦀️.rs`
- new `✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/command-overtaking.json`
- changed `✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧾️domain/🖼️picture/🔢️grid-scene/🦀️.rs`
- changed `✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧾️domain/🖼️picture/🔢️grid-scene/🧪️tests/🔬️unit/🦀️.rs`
- new `✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧾️domain/🖼️picture/🔢️grid-scene/🧪️tests/🟦️.ts`
- new `✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧾️domain/🖼️picture/🔢️grid-scene/🧫️fixtures/🔣️.json`
- changed `✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🦀️.rs`
- changed `✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🧪️tests/🔬️unit/🦀️.rs`
- changed `✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/🏊️pool-table/🦀️.rs`
- changed `✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🏊️pool/🧪️tests/🔬️unit/🦀️.rs`
- changed `✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📋️manifest/🦀️.rs`
- changed `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🚧️WindowContentDeadLine/🟦️.tsx`
- new `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🚧️WindowContentDeadLine/🧪️tests/🟦️.test.ts`
- new `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🚧️WindowContentDeadLine/🧫️fixtures/🔣️.json`
- changed `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🖼️presentation/📐️layout/🟦️.ts`
- new `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🖼️presentation/📐️layout/🧪️tests/🟦️.test.ts`
- new `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🖼️presentation/📐️layout/🧪️tests/🧫️fixtures/🪟️window-of-kind.json`
- changed `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📌️ChromePanels/🟦️.tsx`
- changed `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📌️ChromePanels/🖥️display-panel/🟦️.tsx`
- changed `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📌️ChromePanels/🧪️tests/🧩️component/🟦️.tsx`
- changed `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🗂️settings-and-marketplace-tabs/🟦️.ts`
- changed `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📐️layout-hotkeys/🟠️handle-template-drop/🟦️.ts`
- changed `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📋️panel-hosting/🔶️brand/🟦️.tsx`
- changed `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/💾️browser-document/🪧️notice/🟦️.tsx`
- changed `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/💾️browser-document/🧪️tests/🪧️band.test.tsx`
- new `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/📄️document-file-commands/🟦️.ts`
- new `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/📄️document-file-commands/🧪️tests/🟦️.test.ts`
- new `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/📄️document-file-commands/🧫️fixtures/🔣️.json`
