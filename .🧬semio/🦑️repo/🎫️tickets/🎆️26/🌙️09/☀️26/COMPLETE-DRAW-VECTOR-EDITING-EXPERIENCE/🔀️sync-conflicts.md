# 🔀️ The 82 conflicting files (nothing applied)

Base of every proposal: the peer's present content (`~/semio-draw-backup-2026-12-23/clashes/theirs/`), complete. "Ours" is what differs from the nearest published version of the file. Method: each file compared with all its published versions; overlapping hunks read by hand.

| class | files |
|---|---|
| lock and generated files: not merged, regenerated later | 68 |
| ours added on top, no overlap with the peer | 4 |
| both add different things at one place: keep both | 6 |
| the same behaviour changed both ways: **your decision** | 4 |

## One feature twice? Kept documents

Yes. Both give the user "my documents here": list, open, name, come back to the last one.

| | peers: local documents (g1-m15) | ours: DocumentLibrary + browser store |
|---|---|---|
| where documents live | folder catalogue `os.config.local-catalog` in the data folder (needs the desktop or dev server) | the browser (IndexedDB), for the static site |
| what it shows | dialog: list with change time, rename; name in the navbar and page title | start view with thumbnails, create and open file; save state; take over from another tab |
| "last document" | per page: document and window (`useLastDocumentV1`) | `localStorage` key, chooses the start document |

**Proposal:** one kept-documents feature with a storage port (list, open, create, rename, remove, changed time, picture, last document). The peers' module is the base for commands, texts, dialog, navbar name and title; our browser store becomes the second provider of that port (the folder catalogue is the first); our thumbnails and start view become views of the same list; one "last document" memory. Until then they stay side by side. **Since 11:01 there is a third line**, see below.

**Updated by `🗄️browser-storage-lines.md`:** compare and recommendation for the third line are there; its folder seam is preferred over the port below.

## Decided: one feature, built after the first draw release

Until it is built: no new library features, only faults (aa3cfb07400378c9a). Nobody builds further on two lines.

**Port `KeptDocumentsV1`** (schema first, `🏛️ShellHost/🗂️local-documents/🧬️schema`):

| member | meaning |
|---|---|
| `list({deleted?})` | `{id, name, schema, changedAt, since: "changed" \| "added", deleted}`, last changed first |
| `create(name, schema)`, `rename(id, name)`, `duplicate(id, name)` | name rules and free names from the peers (`documentNameV1`, `freeDocumentNameV1`) |
| `remove(id)`, `restore(id)`, `purge(id)` | optional capability |
| `open(id)` → binding | the persistence binding the shell's own open path takes |
| `thumbnail(id)` | PNG or `null` |
| `file(id)`, `adopt(bytes)` | optional: one document as a file and back |
| `remember(id, windowId?)`, `remembered()` | the one "last document" |
| `subscribe(listener)` | the list changed |

Capabilities a provider lacks are declared, so the views hide them instead of failing. Writer claims and take-over stay inside the browser binding, not in the port.

**Steps** (each with a language-agnostic fixture run against both providers, expected values cross-checked with `fake-indexeddb` for the browser side and the `fs` journal for the folder side):

1. Receive the peers' modules (published 11:01, see below).
2. Schema of port, entry and capabilities; EN and DE words from the peers' table, ours merged into it.
3. Folder provider: an adapter over the peers' local catalogue and commands, no behaviour change.
4. Browser provider: the same port over `BrowserLibraryV1`; `BROWSER_LAST_DOCUMENT_KEY_V1` and `useLastDocumentV1` become `remember`.
5. Dialog, navbar name and page title read the port; our start view and thumbnails become views of it.
6. Remove `documentLibraryViewV1`, `openKeptDocumentRef` and the second word table.

## Published at 11:01 by g1-m20 (after the proposal above)

- **The five missing modules are published now** (`local-documents`, `guest-recovery`, `empty-state`, `document-size`, `new-document`, plus `document-rebind`). Their importers are g1-m15's published files; the hashes equal g1-m15's own copies. No blocker is needed. The two "missing exports" of my typecheck (`openExtensionRouteV1`, `pickedFileOtherEntryTextV1`) were published all along; my scratch copy lacked them.
- **A third documents line:** `🏪️store/👷️worker/📁️folder/🌐️browser` (the data folder of a shell without a server, in IndexedDB) and `🏛️ShellHost/🗃️browser-documents` (save band and document list), already imported by the shell host. It is a browser store too. Before step 4 its `BrowserFolderV1` and our `BrowserLibraryV1` must be compared and one kept; if theirs carries thumbnails and take-over, the peers' folder provider serves both places and our store goes. g1-m20 also published static-site pages (`🧑‍💻dev/🌐️site`).
- **A peer's work was replaced in the published state:** g1-m20's 11:01 puts carry no base and drop what g1-m15 had published: `🏛️ShellHost/🟦️.tsx` (all 18 added lines, the local-documents wiring; g1-m15's version is blob `cb2c14a1`, 10:07) and `🏛️ShellHost/🔶️core/🟦️.tsx` (2 of 2). Nothing is lost for good; nothing was changed by me. g1-m15 and g1-m20 have to join them.

## Decisions taken (prepared in `clashes/merged-reviewed/`)

1. Transfer scope: peer's return and actions complete; our `openKeptDocumentRef` catalogue lookup on top (the peer has no such opener).
2. Unload: peer's warning with `silent`, now also on a write failure; our held update beside it.
3. Save failures: one list and word table; our store's `quota` maps to `quota-exceeded` and `follower` to `open-elsewhere` (edited in the folder write module and the save-state view). Note: the rule "open in another tab with nothing pending counts as saved" now applies to the peer's `open-elsewhere` too.
4. Core loader: the peer's packed loader handles split packed sites; for the published `.wasm.gz.bin` its fallback streamed and set the memory maximum but decided by file name only. Our byte sniffing (works when the server already decompressed) is inside that one path now.

## Typecheck of the prepared TypeScript (scratch copy, peers' published files overlaid)

13 files checked one by one with tsc 5.9.3. No own type errors in 8. In `ShellHost`, the transfer scope and the canvas footer every error is something no peer has published: modules (`🗂️local-documents`, `🚑️guest-recovery`, `🈳️empty-state`, `📏️document-size`, `🆕️new-document`), two exports, `renameCurrentDocument`, and the implicit-any errors that follow. The build-config file `🕸️wasm/🔣️policy` was checked later: its one own error is `ownedSourceProductsRootV1`, which g1-m02 has published and this tree does not have. **Not checked:** anything in Rust, any test, any behaviour. The scratch copy was removed afterwards.

## Regenerate, with

- every `Cargo.lock`: `repo dependencies lock`
- `🗂️schema-document-index/…/🖍️draw.json`: `repo run @semio-tech/dsl-derive-rs:generate-schema-index`

## Ours on top, no overlap (safe to prepare)

- `🧰️framework/Cargo.toml` (g1-m20): three workspace members of ours (retained tree content, paint document, paint stroke). The peer's board member stays (our copy had dropped it; the crate exists).
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📁️folder/✍️write/🟦️.ts` (g1-m20): reads and writes the folder archive through the browser store (archive lane, images).
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📁️folder/🟦️.ts` (g1-m20): polling and resuming use that archive binding.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📁️folder/🫧️images/🟦️.ts` (g1-m20): exports the image blob store and a document's reference lines.

## Both add something at one place (keep both)

- `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🦀️.rs`: not ours: terrain overlay taken from g1-m07 against g1-m16's scene declarations; one `use` line needs the union of names.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts`: ours registers three DocumentLibrary suites; the peer removed neighbouring lines.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📋️panel-hosting/🔶️brand/🟦️.tsx`: ours adds the language switch and save state to the navbar; one dependency list needs both sets.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖼️canvas-footer/🔸️canvas/🟦️.tsx`: ours mounts the document library; peer mounts "last document"; two imports, two elements.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🟦️.tsx`: ours shows the creation progress band; peer adds the local documents dialog.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🕸️wasm/🔣️policy/🟦️.ts`: ours passes the input store for reuse; peer passes other new options to the same call.

## Regenerate, do not merge

- `🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index/✏️s/🔌️plugins/🖍️draw.json` (schema index, generated; ours lists `new-drawing` and `toggle-layer-flag`).
- `✏️s/Cargo.lock`
- `✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/Cargo.lock`
- `✏️s/🔌️plugins/➗️mathematical/🗿️artifacts/➗️equation/Cargo.lock`
- `✏️s/🔌️plugins/🀄️wfc/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/Cargo.lock`
- `✏️s/🔌️plugins/🌀️procedural/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/Cargo.lock`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.lock`
- `✏️s/🔌️plugins/🌍️gis/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/Cargo.lock`
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/Cargo.lock`
- `✏️s/🔌️plugins/🎞️animate/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🎞️animate/🗿️artifacts/🎬️presentation/Cargo.lock`
- `✏️s/🔌️plugins/🎬️sequence/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🎬️sequence/🗿️artifacts/🎬️sequence/Cargo.lock`
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.lock`
- `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/Cargo.lock`
- `✏️s/🔌️plugins/💡️reasoning/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/💡️reasoning/🗿️artifacts/🔌️wires/Cargo.lock`
- `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/Cargo.lock`
- `✏️s/🔌️plugins/📕️norm/Cargo.lock`
- `✏️s/🔌️plugins/📕️norm/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚖️en1990/Cargo.lock`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/Cargo.lock`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/Cargo.lock`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/Cargo.lock`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏋️en1991/Cargo.lock`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏛️en1992/Cargo.lock`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/Cargo.lock`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/Cargo.lock`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/Cargo.lock`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧩️en1994/Cargo.lock`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/Cargo.lock`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪨️en1996/Cargo.lock`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪵️en1995/Cargo.lock`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪶️en1999/Cargo.lock`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/Cargo.lock`
- `✏️s/🔌️plugins/📜️imperative/🗿️artifacts/📜️procedure/Cargo.lock`
- `✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/Cargo.lock`
- `✏️s/🔌️plugins/🔱️trinity/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/Cargo.lock`
- `✏️s/🔌️plugins/🕸️dag/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🕸️dag/🗿️artifacts/🕸️dag/Cargo.lock`
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📜️docx/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📝️md/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📽️pptx/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔤️txt/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧾️json/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/Cargo.lock`
- `✏️s/🔌️plugins/🗒️note/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/Cargo.lock`
- `✏️s/🔌️plugins/🧩️puzzle/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/Cargo.lock`
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/Cargo.lock`
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/Cargo.lock`
- `✏️s/🔌️plugins/🧱️block/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🪐️space/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🪐️space/🗿️artifacts/🏠️home/Cargo.lock`
- `✏️s/🔌️plugins/🪐️space/🗿️artifacts/🪐️space/Cargo.lock`
- `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/Cargo.lock`
- `✏️s/🧑‍💻dev/💡️services/Cargo.lock`
- `✏️s/🧑‍💻dev/🧩️composition/Cargo.lock`
- `🌎️hub/Cargo.lock`
- `🧰️framework/Cargo.lock`

## Not covered

- The 17 files that merge cleanly and the 3 without a base are in `clashes/plan.json`; a clean line merge is not proof that it builds.
- No Rust file was compiled and no test run. Draw knowledge from ade985947885aad60 was asked for: the only conflicting draw file is the generated index.
