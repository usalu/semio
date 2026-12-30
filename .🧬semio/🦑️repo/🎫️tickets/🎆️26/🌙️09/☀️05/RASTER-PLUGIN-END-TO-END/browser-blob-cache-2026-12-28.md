# 🫧️ Browser blob cache: never make a needed blob evictable (2026-12-28)

TypeScript only, in `~/.l/raster/second`. No Rust built or edited.

## 🛟️ Behaviour

A blob leaves the pinned store (moves to the evictable cache, or is deleted by `collect`) only when **the stored documents
are all readable** and either **none needs it** or **a hub confirmed it stores it**.

- Every other case keeps it pinned. A released blob that must stay is filed under the holder `retained:needed` and looked at
  again at each later acknowledgement.
- A blob another holder still has stays pinned, hub or not. Two documents sharing a picture each hold it, so deleting one
  leaves it; a document that names it without holding it keeps it through the needed list.
- Without a hub nothing is ever marked confirmed, so nothing a stored document needs becomes evictable.
- An unreadable list, line, tree node or database: the whole answer is "unknown" and nothing is given up, confirmed blobs
  included.
- A store constructed without saying where documents are (`documents` option) evicts nothing.

## 🧭️ Decisions

- **Stored documents** (`🧱️blob-cache/🛟️retention`): the drawings of the browser store (their `references` rows, deleted
  drawings included until purged) and the outbox (reference lines of edits no hub or folder confirmed). Line-based documents
  go through `documentReferences(snapshot, history)` and the tree walk.
- **Browser data folder** (`/@browser`) documents are not in that list: their holder pins them until the document is removed.
- **Two tabs**: the needed list is read before the demoting transaction. This is safe because a saver pins under its own
  holder *before* it names a blob, and a demotion never removes another holder. No test interleaves a save with a demotion.
- **Hub confirmation**: a `confirmed` mark on the pinned record, set when an upload completes and when a blob is fetched from
  the hub. It is per blob, not per hub. Re-pinning a cached blob starts unmarked (keeps more, never less).
- **Save path**: besides what the program reports, the save now pins what the `.spr` record of `parent_spr` lists.
- **Storage full**: unchanged path (`storage.full` → `browser-quota`, texts in English and German); now covered by a test
  through a real save: the save is refused, the previous revision reads back.
- `BrowserStoreErrorV1` no longer uses a parameter property: Node's type stripping rejects it and the blob modules now reach it.

## ❓️ The snapshot's list record (was optional, now required)

An optional record was not safe: a file without it said either "names nothing" or "written without the list".

- Every writer writes exactly one `REC_REFERENCES`, empty when the snapshot names nothing. The lines live in
  `HistoryLog.references`, so decode and re-encode (append, re-identify, compaction, resume) keep them.
- A missing or second record, or an unreadable line, refuses the file (Rust `decode_history`, `history_stored_references`,
  the retained source decoder for persisted documents; TS `historyStoredReferenceLines`). No compatibility path.
- `ArtifactStoreSnapshot::references()` (the trait the notes called `ArtifactSnapshot`; default none) fills it from the
  snapshot stored in the file: the genesis snapshot, or the shown one for a fresh pair. Shooting overrides it.
- Shared rows: `📡️spr/📜️history/🧪️tests/🧫️fixtures/🧺️snapshot-references/🔣️.json` (TS passes; Rust not compiled).

**Rust is not compiled.** Check order sent to a2067b8d1169e99e1 (history, store text io, engine, plugin, shooting, kernel wasm).

Still open:

- The text carrier of a history has no place for the list; an `.spr` made from text names nothing.

## 🪟️ Two tabs, and an import before its edit is stored

- `🧱️blob-cache/🧪️tests/🪟️two-tabs`: a save against purge, release and a full cache started at each of 80 turns; a copy
  against a purge with its hold delayed by each of 80 turns; a release before the save.
- Found and fixed: a copy (`duplicate`, "open as new") ignored blobs its hold could not find. It is refused now (without the
  check the copy test fails).
- A byte file a command only reads was released as soon as the command was admitted; it is released after every admitted
  command has settled (`releaseByteFilesAfterV1`). Other imported byte files: see below.

## 🗣️ One unreadable document

The notice names it, in English and German ("“Holiday” cannot be read completely. Until it is deleted for good, no stored
pictures or files are freed."): the store reports the name, a `BroadcastChannel` carries it to the page, and
`📚️DocumentLibrary/🧱️unreadable-document` shows it until acknowledged or everything is readable again. An unconfirmed hub
edit is named by its document id. The component has not been seen in a browser.

## 🧊️ The `model-file` failures

9 failures: `port-ui-tests-2026-12-27.r2.patch` added `above !== undefined ||` to the command-wire guard in
`document-load-effects`, while the newer shared test expects inline files above the wire to be refused for a program without
its own wide wire. Fixed: the skip is gone, and `shooting/importAsset` and `shooting/replaceAsset`, which have their own
command bridge (the reason for the skip), are listed in `media-import`. 15/15.

## 🗂️ Changed files (under `🧰️framework/🛍️products/💻️os/🔨️modules/`)

`🏪️store/👷️worker/`:

- `🧱️blob-cache/🛟️retention/🟦️.ts`, `🧱️blob-cache/🛟️retention/🌐️browser/🟦️.ts` (new)
- `🧱️blob-cache/🗄️store/🟦️.ts` (gate in `acknowledge` and `collect`, `confirm`, `documents` option)
- `🧱️blob-cache/🧬️schema/🟦️.ts`, `🔣️.json` (`confirmed`)
- `🧱️blob-cache/🧪️tests/🛟️retention/🟦️.ts`, `🧫️fixtures/🛟️retention/🔣️.json` (new)
- `🧱️blob-cache/🧪️tests/🟦️.ts`, `♻️collection/🟦️.ts`, `🗄️indexeddb-double/🟦️.ts` (`getAll`)
- `📮️hub-outbox/🗄️durable/🟦️.ts` (`referenceLines`), `📮️hub-outbox/🔁️restore/🟦️.ts`
- `📁️folder/🌐️browser/🗄️indexed-db/🟦️.ts`, `📁️folder/✍️write/🟦️.ts`
- `🫧️blob-transfer/🟦️.ts` (`BlobUpload.hashes`), `🫧️blob-transfer/🚚️document/🟦️.ts`

Added later: `🧱️blob-cache/🛟️retention/🌐️browser` (notice channel), `🧪️tests/🪟️two-tabs`,
`📚️DocumentLibrary/🧱️unreadable-document` (new), `🌐️browser-store/📚️library` and its test, `🎞️media-import` and its
command-wire test, `📥️document-load-effects`, `📡️spr` (history, schema, io, retained decoder, unit tests, fixtures),
`🏪️store/🚪️io` and `document-spr-pack-and-history-composition`, store engine publication, salvage test, shooting binary
snapshot.

Elsewhere:

- `🏪️store/🌐️browser-store/🟦️.ts`, `🫧️images/🟦️.ts`
- `📡️spr/📜️history/📇️head/🟦️.ts`, `📡️spr/📜️history/🧪️tests/📇️head-record/🟦️.ts`
- `📺️renderer/🧑‍🎨engine/🧱️elements/`: `📚️DocumentLibrary/🪝️shell/🟦️.tsx`,
  `🏛️ShellHost/📤️document-transfer-tabs/🫧️byte-files/🟦️.ts` and `🧪️tests/custody.test.ts`,
  `🛠️ShellHelpers/🗄️document-originals/🟦️.ts` and `🧪️tests/🟦️.ts`,
  `🛠️ShellHelpers/🗂️byte-file-import/🟦️.ts` and `🧪️tests/🟦️.ts`

## 🧪️ Tests (run 2026-12-28)

Bun 1.4.2 (`~/Library/Caches/semio/runtimes/bun/90987a…/bun`), one process over 23 files of this work: **154 passed, 2
failed**: `others receive every edit` (passes alone, 3 of 3; fails after other files share the process's IndexedDB) and a
browser-store test whose fixture `thumbnail-authority.json` this tree lacks. `blob-port` and `shipped-roots` pass under Bun
(with a 60 s limit); vitest had failed them. `repo test` was not used.

vitest (renderer suites) and `node --test` agree where they overlap; `keep-stored/🐚️shell` (3) fails the same way in the live
tree. `tsc` shows nothing new in changed files except the missing `stuck-program` import.

## 🚧️ Not done

- Member documents' histories inside an archive are not read for their records.
- TS cannot read reference lines from history edits in a stored archive; the browser store relies on the list its saves keep.
  That list only grows until the drawing is purged, so dropping history frees nothing.
- A document in the dev server's folder is not stored in the browser; its blobs are on that server's disk, which is not a hub.
  They become evictable after release, as before.
- One unreadable document stops all eviction for the origin.
- Not run: a real browser (the `🌍️browser` pages), real IndexedDB, any Rust, the full repo test suite.

## 🔁️ Second round (2026-12-28, after 01:00)

**Loading compares.** The parse path (`parse_decoded_document_spr_headed`), the retained hydration (`BindGenesis`, with the
retained decoder keeping the lines in admitted allocations) refuse a history whose list differs from what the snapshot
names, with a message in English and German (`HISTORY_REFERENCES_DISAGREE`; hydration answers `Malformed`). Nothing is
rewritten. `empty_document_spr` takes the snapshot (about 45 call sites in plugins and hub edited by script);
(Replaced by the third round: the refusal is at writing.)

**Imports are released.** A staging holder names its document (`byte-file:<document>:<uuid>`). After an archive is stored
and its holder pinned (browser store, browser data folder), and after a hub confirmed an upload, `settle` ends the staging
holds of that document on those blobs. 50 imports leave one holder. The dev server's folder keeps them. A byte file
imported into a program that is not yet a stored document keeps its pin under an empty document name.

**Folder and hub use the list.** Worker: folder writes include the record's lines; a hub bootstrap pair fetches what its
list names (`fetchSnapshotImages`); test: a second device with only the snapshot receives every blob. Native actor: a
folder archive secures the listed images, a bootstrap fetches them. (See the third round for native byte files and the hub.)

**Shooting** `CreateAsset` and `ChangeAssetUrl` declare `references()` (Rust test in the play app, not compiled).

**Draw's fonts, what is needed (no change made).** `ImportFontAsset` reads `base.fonts`, but `DrawingSnapshot` here has
only `layers`, `assets`, `artboard`. Needed: the field `fonts: PagedMap<DrawingFontAsset>` (artifact state) in the schema
and every codec of the snapshot and its diff; then `ArtifactStoreSnapshot::references()` on it, mapping each
`DrawingFontAsset::reference()` to `StoredReference::Bytes`. The mutation already declares its reference.

**`others receive every edit`** was test-only: one outbox per process stays bound to the first suite's database, and both
suites used the document id `document`, so the second rightly replayed the first's unsent edits `e1`, `e2`. The suite now
uses its own document. The product keeps outbox entries apart by user and document.

**Tests.** Bun 1.4.2, 25 files in one process: 173 passed, 1 failed (missing `thumbnail-authority.json`). vitest renderer
suites: 93 of 93. `check` has the command-wire fix too (ae26c5eb8112e9deb).

**Not compiled:** all Rust, including the loader comparison, the retained decoder change and the native actor.

## ✍️ Third round: no writer takes bytes without a list (2026-12-28, after 01:30; Rust not compiled)

Every function that starts a history from pack bytes takes the list as a parameter (`empty_document_spr_listing`,
`genesis_member_envelope_pack`, `HistoryAppender::begin`); `opaque_empty_document_spr` is gone.

| Caller that holds bytes | Where the list comes from |
| --- | --- |
| child genesis (children and envelope ingress, 4 sites) | `MemberFactory::genesis_references`, decoding the pack as the member's declared type |
| composed import (`io-mechanism`) | `ComposedMember.references`, filled from the typed child (`encode` and 6 plugin literals) |
| CAD spatial archive, BRep source member | the typed member snapshot |
| folder actor's genesis | `BackboneMessage::Genesis.references`, set by the sender that holds the snapshot (wire change, TS twin and golden rows) |
| hub space import, energy example load | the pack decoded as its typed snapshot (`import_os_space_from_pack_alone`) |
| MCP initial document (JSON import) | an empty list; the load that follows compares and refuses before anything is stored |

A pack that does not decode is an error before anything is written. Tests: a member envelope minted from bytes carries the
list it was given (Rust, not compiled).

**Retained load path**: `MemberOpenDiagnostic::References` and fault `plugin.document-load.history-references`, notice in
English and German. **Native sync**: `StoredLink` walks image and byte-file trees for upload, fetch, folder securing and
snapshot fetch. **Hub**: the pair route walks what the history lists and answers 424 with `sync.snapshot-incomplete`, both
languages and the missing addresses; batch admission checks byte files too; the worker passes it on and the shell shows the
notice. No Rust test exercises the hub refusal; the TS handling of 424 is untested.

Other plugins and hub files: `gap2-plugin-and-hub-files-2026-12-28.md` (told a088d92bc89e8eee2).

Pre-existing failures met on the way, same in the live tree: two `📡️actor-backbone` tests, `contribution-notice`; the
framework-notices fixture lacks the `document.archive-full` row another change added.


## 🕳️ Fourth round: the hub's refusal and what the app does with it (2026-12-28, after 01:40)

- `424 sync.snapshot-incomplete` was final (the document socket closed). It is now transient: the existing backoff loop of
  `🎬️actor-activation` repeats the request while the lease lives, the person is told once per lease (EN/DE), and the
  document opens when the hub serves it.
- Found while writing the hub test: the canonical-pair hub tests serve `b"verified-spr"`, which is no history, so the new
  check would answer 500. The testkit now writes a real history with an empty list (`saved_history_for_test`).
- Notice `document.archive-full`: EN and DE present; fixture row and schema prefix `document` added in `second`; a088
  applied both to live (freeze `a3df-notices-2026-12-28`, test not run there). `check` still misses both (coordinator's release source).

| Test | State |
| --- | --- |
| `🚀️artifact-bootstrap/🧪️tests/🫙️incomplete-pair/🟦️.ts` (refused twice, told once, EN/DE text, nothing installed or archived, opens after) | 1 pass |
| worker law suites (vitest) | 104 pass |
| 25 bun files | 173 pass, 1 fail (missing fixture `thumbnail-authority.json`, as before) |
| framework notices (bun) | 5 pass |
| Rust hub test `canonical_pair_route_withholds_a_document_until_every_named_file_has_arrived` | written, not compiled, not run |

Not covered by a test: the backoff loop itself together with a live document socket, and the shell showing the notice on
screen.

Changed: `🚀️artifact-bootstrap/🟦️.ts`, its new test, `📬️document-event-messages/{🟦️.ts,🕳️snapshot-incomplete/🟦️.ts}`,
kernel notice fixture and schema, `🌎️hub/🧪️tests/🔬️bin-unit/` (testkit `🌱️document-seeding`, boot `🦀️.rs`,
`🗂️admin-extension-and-canonical-pair-laws`).

## 🏷️ One name of an image (coordinator decision, 2026-12-28)

The blob store's address (`ByteReference {root, byteSize}`, byte tree) is the one name; a5124 owns how bytes travel, this
side owns what is saved, listed and kept. In conflict with it (read, not changed):

- `🗄️document-originals` names a whole original as flat `blake3:<BLAKE3 of the file>` (kernel `📦️document-original`, wgpu
  original read, `local-original-effect`). Above 65,536 bytes this differs from the tree root.
- The hub HTTP `/spaces/…/blobs` route addresses a body by its flat BLAKE3 too.
