# 🛬️ Landing plan: live-next into the live tree

Dry run of 24 December, 00:44, view of 02:13. Nothing was written into the live tree. The numbers age quickly: repeat `sh landing-dry-run.sh`, `python3 landing-names.py`, `python3 landing-batches.py` and `python3 landing-doc.py '<time>'` right before the landing.

## What has to be settled first

1. **517 files the build needs are in no publication** (24 December 23:50; 935 at 22:50), 25 more only in an older text. Blocker g1-m14-719. We land only our own files. **None of ours needs one of them** (`landing-depends.py`, table `live-tree/landing-depends.tsv`).
   - **The hub loads after our landing.** The manifests of nest the hub needs are published since. Tested with the manifests alone (`hub-lock-test.sh`): live's manifest with nest, our lock with nest, `--locked`. Condition: these manifests have really arrived in live here; at 23:50 none of the ten the hub names had. Before writing the lock, run the test again and look at live itself.
   - **One lock is enough, the one with nest.** It also loads when nest's lines are not in the manifest. A lock without nest fails as soon as they are, so it is not made. If a single manifest of nest is missing, the hub loads with neither.
   - **Still broken until the authors publish, with or without us:** nest (sources of the engine), the stdio-cad component (DWG crates `edits` and `scene`), remodel (`io/🔎️inspection`).
   - Four files of trinity's `rewriting/🤖️generated` (rule, registry, index) equal the author's and land with ours.
2. **The replica of this Mac publishes too slowly:** 9 to 38 files an hour since 11:00. About 540 files are new to the fleet (blocker g1-m18-656).
3. **The replica may refuse 273 norm files.** They restore the state before a rollback of 17 December. The fleet has seen these texts, so the replica treats them as old; this morning at 10:06 a restart replaced them in live. Its owner has to say how a restored text is published. Without that, norm falls back again after the landing.
4. **A pause of the others**, at least for lowpoly, remodel, forms, layout, trinity and stdio, whose authors publish every few minutes.

## Size

| Files | Action | Reason |
|---|---|---|
| 47 | group | g1-m21, 14:24 to 14:52, published without a base |
| 40 | hand | CONFLICT |
| 12 | hand | younger publication, corrected here |
| 4 | hand | no base |
| 2410 | keep | newer text of others |
| 46 | keep | newer text of others, not in live yet |
| 39 | keep | deleted by its author |
| 17 | keep | newer text of others, taken out of live-next |
| 6 | keep | newer text of others, holds ours |
| 183 | lock | made again from the manifests after the landing |
| 29 | merge | both changed |
| 10 | merge | after the dry run |
| 273 | write | restores the text before the rollback of 17 December |
| 160 | write | live holds an older publication |
| 134 | write | ours, live unchanged since the clone |
| 112 | write | new in live |
| 63 | write | after the dry run |
| 14 | write | live holds a text of the 10:07 backlog |
| 3 | write | ours, holds theirs |
| 1 | write | ours against a newer text: the newer text drops table-model and value-model, which the mounted table exchange imports |
| 1 | write | ours against a newer text: the newer text drops check-evidence and sheet-checks, which the code imports |

`write`: our text goes into live. `keep`: the text in live stays, or the newer one that is still on its way. `merge`: merged automatically. `hand` and `group`: see below. `lock`: made again at the end.

**Corrected since the numbers of 18:43.** The earlier dry run would have written over 17 newer files of others: files I had taken in once and out again counted as taken in. They now stay as they are: g1-m01's tool-run change (15) and g1-m15's surface change (2).

## Order

Tested by names on live plus the batches so far (`landing-batches.py`, table `live-tree/landing-batches.tsv`): after every batch no name is used that is declared nowhere, apart from the places named below. Signatures, fields and enum variants are not seen by this test, only the compiler sees them.

| Batch | Files | Content | Proof before the next one |
|---|---|---|---|
| 0 | 156 | New files that nothing mounts yet: energy 115, bim 15, framework 23, trinity 2, one more | `missing-mounts.py` finds no more gaps than before |
| 1 | 15 | Framework modules: decoding, job context, diagnostic, argument schema, styling | check of the 9 crates below |
| 2 | 22 | Store and history | check of the 11 crates below |
| 3 and 4 together | 86 | Plugin framework, other os modules, gateway | check of `semio-os-mcp` and `semio-plugin` |
| 5 | 2 | Hub manifest, note's component | `loads.sh` for the three workspaces, check of `semio-hub-note-component` |
| 6 | the rest | Plugins, one after the other | `semio-hub-<plugin>-component`, see below |
| 7 | 181 | Lock files, made again from the manifests | `loads.sh`, `live-lock.py` |
| 8 | 2 | `🦑️repo`: four folder names in `taxonomy.json`, one client file | only with its owner's approval |

- **Batches 3 and 4 cannot be separated:** `renew_command_currencies` goes out of the plugin host and out of the gateway.
- **Order within batch 6:** first plugins only we changed (norm, fem, energy, bim, note, puzzle, and the small ones), then those with one decision per group (block, architect, process, stdio, draw, raster, gis), at the end those whose authors are at work (forms, lowpoly, remodel, trinity, layout, shooting, playbook).
- **lowpoly and remodel must start from the author's text.** With ours, two names their newer files use would be gone: `parsed_mutations` and `REMODELING_IMPORT_MAXIMUM_BYTES`.

Crates of batch 1: `semio-framework-diagnostic`, `semio-framework-value-native-receiving-frame`, `semio-framework-value-native-receiver-protocol`, `semio-ui-styling`, `semio-ui-wgpu-render`, `semio-framework-manifest-arg-schema`, `semio-framework-test-fixtures`, `semio-framework-job-context`, `semio-framework-job`.

Crates of batch 2: `semio-os-store-initialization-runtime`, `semio-os-store-initialization-replay`, `semio-os-store-ledger`, `semio-os-store-replay-post`, `semio-os-store-sync-native`, `semio-os-store-sync-folder`, `semio-os-store-read`, `semio-os-store-text-io`, `semio-os-kernel`, `semio-os-store-canonical-json`, `semio-os-history-schema`.

### Rehearsal

The finished result stands in `.cache/live-tree/view`: live, the publications of others that are still on their way to this Mac, and our landing on top. Nobody has compiled this mixture yet. `sh landing-all.sh` builds it again in place and writes only files that differ. `live-tree/rehearsal.tsv` holds source, SHA-256 and path of every file that differs from live; **the landing copies exactly these bytes**; rows marked `read from …` and `others, not here yet` come from their authors, not from us. All 903 files to write, merge, resolve or decide are in it; nothing is held back. The final build comes from this copy.

- **By-hand files:** solved by rules per conflict (`live-tree/landing-resolve.json`, `landing-resolve.py`), so they can be repeated when an author publishes again. A new conflict without a rule stops the script.
- **Files where our text wins against a newer one:** `live-tree/landing-ours.tsv`. The newer manifest of vdi3805's inferences drops two crates its code imports; the published manifest of `tests-05-4` lists a dependency twice. The newer test manifest of sequence drops two crates its code imports.
- **Found by the rehearsal and corrected:** automatic merges of manifests could name an entry twice (gismap, remodel).
- **Not in it:** the two files under `🦑️repo`.

**Checked so far, nothing compiled:** the three workspaces load with `--locked`; all landed Rust files parse; every three-way file holds the names of both sides, except those the author replaced; the imports of the gateway and all plugins miss nothing that live-next does not miss as well.

**Commands:** the copy registers 2,445; none that live or live-next has is missing (`live-tree/view-commands.md`, made by `view-commands.py <view> <live> <live-next>`).

**State of 25 December 02:13.** A run is now: `origin-group.py` per author, `sh landing-all.sh`, `sh view-finish.sh`. The last one puts later changes of live-next on top (`view-late.py`), makes the locks again (`view-locks.sh`) and runs the checks by name: `half-changes.py` (a use whose definition only a newer publication has), `view-undefined.py` (names, constants of a type, private fields; read the hits), `live-uses.py` (crates used and not declared).

- **g1-server announces what its own disk holds, often an older text, with a new time.** For the manifests of g1-m21's group ours wins whoever announces them; in folders read from an author the author's disk wins.
- **Added by us:** the test dependency `semio-framework-async-macros` in semio-os-store-text-io (no version of the manifest has it).
- **`✏️s/Cargo.lock` does not load with `--locked`,** in live-next neither. It needs packages this Mac's index does not know. Nothing we build asks there.

**Read from the authors.** `origin-group.py <machine> <folder>…` compares a folder on the author's machine with the publications and reads what is unpublished or newer. The folders are in `live-tree/rehearsal-origins.tsv`; read them again before the landing, since the authors go on working. A publication newer than the reading wins. A group that has to fall back to live-next goes into `live-tree/rehearsal-fallback.tsv` (none now):

| Folder or file | What is missing |
|---|---|


### After every batch, on live

1. `python3 landing-check.py <list>`: every written file still has our text. Again after 10 minutes, and once more when the replica has published it.
2. `python3 landing-names-check.py`: every three-way file holds the names of both sides. Tried before the landing it reports gaps, as it must: 38 lists in live, 32 in live-next. Names given up on purpose stand in `live-tree/landing-names-waived.tsv`.
3. After batch 7: `sh freeze-check.sh --before-build <live tree>`, because the components are not rebuilt yet; `--after-build` once they are. It runs for more than 6 minutes, so start it in the background.

Before batch 1 the present text of every file that will be written is kept, so that a batch can be taken back.

## Held-back groups now

| Group | State at 19:01 | In the landing |
|---|---|---|
| `🦑️repo` | 87 newer files; the missing `store-reach` has arrived | live stays |
| g1-m01's tool-run change | complete, published since about 19:20 | live stays |
| g1-m15's reactor surfaces | complete: `copy_extent` is in live now | live stays |
| lowpoly, three files | the exchange half has been published, the author goes on | by hand, from the author's text |
| manifest of `tests-05-4` | live and live-next hold the same text now | nothing to do |
| energy, window kits | no longer held, both are in live-next | ours |

## By hand: 56 files

| File | Result | Why |
|---|---|---|
| `✒️writer/✒️writer/…/🧬️schema/💡️inferences/📦️packages/🦀️rust/Cargo.toml` | **open** | new since the texts were written |
| `🌀️procedural/🧊️generation3d/…/👁️viewer/📦️packages/🦀️rust/Cargo.toml` | **open** | new since the texts were written |
| `🌀️procedural/🧊️generation3d/…/🚪️io/📦️packages/🦀️rust/Cargo.toml` | **open** | new since the texts were written |
| `🌊️flow/🌊️flow/…/✏️editor/🎭️modes/🧬️generate/🦀️.rs` | **open** | new since the texts were written |
| `🌍️gis/🏔️gisterrain/…/🚪️io/💾️binary/📸️snapshot/📦️pack/🦀️.rs` | theirs | Both sides added the same native snapshot code; theirs has it with docstring |
| `🌍️gis/🗺️gismap/…/🚪️io/💾️binary/📸️snapshot/📦️pack/🦀️.rs` | theirs | Same as gisterrain |
| `🌍️gis/🗺️gismap/📦️packages/🦀️rust/Cargo.toml` | theirs | Both added the table-model crate; theirs also drops the old table crate |
| `🎥️shooting/🎥️shooting/…/✏️editor/📋️manifest/🦀️.rs` | both | Their new commands (PDF export, copy, remove, duplicate, drop) plus our declared arguments |
| `🏛️architect/🏛️program/📦️packages/🦀️rust/Cargo.toml` | **open** | new since the texts were written |
| `💠️lowpoly/💠️lowpoly/…/✏️editor/🎮️commands/📤️media/🦀️.rs` | theirs first | The author is working here; from ours only `scene_mutations`, if it is still needed |
| `💠️lowpoly/💠️lowpoly/…/✏️editor/🎮️commands/📤️media/🧪️tests/🔬️unit/🦀️.rs` | theirs | Tests of the author's new export and import notices |
| `💠️lowpoly/💠️lowpoly/…/✏️editor/📋️manifest/🦀️.rs` | both | Their menus and sizes plus our declared arguments |
| `💠️lowpoly/💠️lowpoly/…/🚪️io/🧪️tests/🔬️unit/🦀️.rs` | both | Their new tests plus our tests with hostile files (`hostile.json`) |
| `📋️forms/📋️forms/…/✍️answering/🦀️.rs` | theirs | The author rewrote the drafts; check that file contents still do not get into them (our one line) |
| `📋️forms/📋️forms/…/✏️editor/🌉️args-bridge/🦀️.rs` | **open** | new since the texts were written |
| `📋️forms/📋️forms/…/✏️editor/🎭️modes/📝️blueprint/🪟️windows/▶️try/🦀️.rs` | **open** | new since the texts were written |
| `📋️forms/📋️forms/…/✏️editor/🎮️commands/↩️reset-try/📦️packages/🦀️rust/Cargo.toml` | ours | Ours names the dependency the merged command needs |
| `📋️forms/📋️forms/…/✏️editor/🎮️commands/✏️patch-step/🦀️.rs` | ours | Ours passes the expected old condition, theirs passes none |
| `📋️forms/📋️forms/…/✏️editor/🎮️commands/❓️add-question/📦️packages/🦀️rust/Cargo.toml` | theirs | Both added the base64 crate |
| `📋️forms/📋️forms/…/✏️editor/🎮️commands/❓️add-question/📦️packages/🦀️rust/🪞️mirror/🦀️.rs` | theirs | Has our mount and two new ones |
| `📋️forms/📋️forms/…/✏️editor/🎮️commands/🎛️patch-question-options/🦀️.rs` | ours | Same as patch-step |
| `📋️forms/📋️forms/…/✏️editor/🎮️commands/📥️import-table-file/🦀️.rs` | theirs first | Younger text of the author; keep our expected old values where it has none |
| `📋️forms/📋️forms/…/✏️editor/📋️manifest/🦀️.rs` | **open** | new since the texts were written |
| `📋️forms/📋️forms/…/✏️editor/📦️packages/🦀️rust/🦀️.rs` | both | Our format constants plus their two member types |
| `📋️forms/📋️forms/…/✏️editor/📦️packages/🦀️rust/🪞️mirror/🦀️.rs` | theirs | Ours only removed two mounts, theirs still uses them |
| `📋️forms/📋️forms/…/✏️editor/🕹️play-app/🦀️.rs` | **open** | new since the texts were written |
| `📋️forms/📋️forms/…/✏️editor/🗣️terminology/🦀️.rs` | theirs first | The author sorted the labels anew; every label of ours that code still uses must exist |
| `📋️forms/📋️forms/…/✏️editor/🧪️tests/🔬️unit/🦀️.rs` | **open** | new since the texts were written |
| `📋️forms/📋️forms/…/✏️editor/🧵️retained-commands/🦀️.rs` | **open** | new since the texts were written |
| `📋️forms/📋️forms/…/🚪️io/📊️tables/🦀️.rs` | both | Their formulas and scores plus our columns for step description and condition |
| `📋️forms/📋️forms/…/🧬️schema/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/🦀️.rs` | **open** | new since the texts were written |
| `📏️layout/📏️layout/…/✏️editor/🧱️create-layout-app/🦀️.rs` | **open** | new since the texts were written |
| `📖️playbook/📖️playbook/…/🚪️io/🔀️exchange/🦀️.rs` | theirs first | Both added option rows; check `allow_other` from ours |
| `📸️remodel/📸️remodeling/…/✏️editor/🎛️artifact-editor/🦀️.rs` | theirs first | Their large rework plus our preparation of the transient store |
| `📸️remodel/📸️remodeling/…/✏️editor/📜️manifest/🦀️.rs` | both | Their new commands plus our declared arguments |
| `🔋️energy/🔋️model/…/🧵️simulation-session/🌦️weather/📚️sources/🦀️.rs` | **open** | new since the texts were written |
| `🖨️raster/🖨️raster/…/✏️editor/📦️packages/🦀️rust/Cargo.toml` | **open** | new since the texts were written |
| `🖨️raster/🖨️raster/…/🚪️io/🏭️format-bridges/📦️packages/🦀️rust/Cargo.toml` | **open** | new since the texts were written |
| `🗄️stdio/📐️step/🏅️standards/🔖️ap214/🪆️subsets/🧱️base/🚪️io/📐️geometry/📦️packages/🦀️rust/Cargo.toml` | **open** | new since the texts were written |
| `🗄️stdio/📐️step/📦️packages/🦀️rust/Cargo.toml` | **open** | new since the texts were written |
| `🗄️stdio/🧿️semio/🔁️exchange/📽️deck/🎞️pptx/🦀️.rs` | ours | Our two lines for the field `blocks` of placeholders |
| `🌎️hub/Cargo.toml` | both | Their nest entries plus our `base64_codec`; only after nest's nine crates have arrived |
| `framework/🔨️modules/🛂️manifest/🧮️arg-schema/🧾️action-arg-definition/🦀️.rs` | both | Two separate functions: our file dialog, their picture original |
| `os/♾️infinite/📦️packages/🦀️rust/🦀️.rs` | theirs | Same correction, the author has it with a wider condition; check the tests of the facade |
| `os/🌉️mcp/🏠️workspace/🗂️guest-document-codec/🦀️.rs` | **open** | new since the texts were written |
| `os/🏪️store/🔄️sync/🖥️native/🧪️tests/💾️durability/appends.json` | ours | Our limit for growth |
| `os/📡️spr/📜️history/🧬️schema/🦀️.rs` | ours | Both raise the copy grant; ours also asks for depth and computational work |
| `os/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔶️core/🟦️.tsx` | theirs | Contains our `documentEdited` and more |
| `os/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗄️shell-uri-documents/🟦️.ts` | both | Theirs has our `documentEdited` in the second list; the first list needs both sides' names |
| `os/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪪️hub-actor/🧬️schema/🔣️.json` | ours | The tests and test data in live already use the form of ours (`actorOfSuccessor`) |
| `os/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧩️module-loader/🟦️.ts` | theirs | Contains our handling of semio faults and unpacks one more error |
| `os/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📤️turn-output/🌀️turn-result.rs` | **open** | new since the texts were written |
| `os/🔌️plugin/⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/📦️document-archive-commands/🧪️tests/🪪️documentless/refusal-kinds.json` | **open** | new since the texts were written |
| `os/🔌️plugin/⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/📦️document-archive-commands/🧪️tests/🪪️documentless/🦀️.rs` | **open** | new since the texts were written |
| `os/🗣️dsl/✨️derive/🔣️mutation-authority.json` | **open** | new since the texts were written |
| `framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json` | **open** | new since the texts were written |

## One decision per group: 47 files of g1-m21

Published on 24 December between 14:24 and 14:52 without a base, so nobody can tell from the journal what they were built on. Proposal per plugin; g1-m21 should confirm it, above all where names are missing in ours.

| Plugin | Result | What and what is missing |
|---|---|---|
| 📕️norm | live stays | 11 files, four lines each: the import and export formats from the model's constants instead of written out. Built on the newest hub version, the constants exist in ours |
| 🧱️block | ours | 12 files. Their manifests are nearest to the state before the hub crates of 23 December and drop `block-hubs`; ours compiles. Missing in ours: the tests `mesh_files` (3d, 5d) and `ply-rs` for them |
| 🏛️architect | ours | 6 files. Ours compiles or is being corrected by the merge agent. Missing in ours: `DEP_TSV`, `DEP_XLSX`, `DEP_ZIP`, `PROGRAM_IMPORT_STDIO_KINDS`, `PROGRAM_EXPORT_STDIO_KINDS` |
| 🏭️process | ours | 3 files. Missing in ours: 32 names (`DEPENDENCIES`, `EXPORT_…_DIALECT`) and the registration of 7 or more formats |
| 💠️lowpoly | live stays | 5 files; the author g1-m11 builds on them |
| 🌍️gis | live stays | 2 files; theirs adds the registration of DXF, PNG, DWG and JSON, the author g1-m07 builds on them |
| 🗄️stdio | ours | 3 files. Missing in ours: the notices about dropped faces, ellipses and entities of the DWG exchange |
| 📋️forms | ours | 2 files, the CSV reader and writer; ours is the later form with the shared table code |
| 🖍️draw | live stays | 1 file, adds two functions, takes nothing out |
| 🖨️raster | ours | 1 file; theirs drops the mount of the image hub |
| 🧰️framework | live stays | 1 test file |

## Names every three-way file must hold

133 files. The full lists are in `live-tree/landing-names.json`; `python3 landing-names-check.py [tree] [part of a path]` compares them with a tree. "Ours" and "theirs" are names added since the common text. The 39 automatic merges were checked: none lacks a name of either side.

| File | Kind | Ours | Theirs |
|---|---|---|---|
| `🌍️gis/🏔️gisterrain/…/✏️editor/🧪️tests/🧫️fixtures/🧫️retained-command-limits/🔣️.json` | group | – | `importTerrain` |
| `🌍️gis/🏔️gisterrain/🦀️.rs` | group | – | `20:s.gis.gisterrain@1/*17:s.stdio.dxf@r12/*`, `20:s.gis.gisterrain@1/*17:s.stdio.png@1.2/*`, `20:s.gis.gisterrain@1/*20:s.stdio.dwg@ac1024/*`, `20:s.gis.gisterrain@1/*22:s.stdio.json@rfc8259/*`, `s.gis.gisterrain.composer.dwg`, `s.gis.gisterrain.composer.dxf` and 6 more |
| `🏛️architect/🏛️program/…/🚪️io/📤️export/🧵️serializers/📊️csv/🔖️rfc4180/✳️any/🦀️.rs` | group | `export`, `let` | `export`, `let` |
| `🏛️architect/🏛️program/…/🚪️io/📤️export/🧵️serializers/📕️xlsx/🔖️ecma-376/✳️any/🦀️.rs` | group | – | – |
| `🏛️architect/🏛️program/…/🚪️io/📥️import/🧩️deserializers/📊️csv/🔖️rfc4180/✳️any/🦀️.rs` | group | `import`, `import_register_grid`, `program←csv: {error}` | `import`, `import_register_grid`, `register`, `program←csv: {error}` |
| `🏛️architect/🏛️program/…/🚪️io/🦀️.rs` | group | – | `DEP_TSV`, `DEP_XLSX`, `DEP_ZIP`, `ecma-376`, `s.stdio.tsv`, `s.stdio.xlsx` and 1 more |
| `🏛️architect/🏛️program/…/🧬️schema/🦀️.rs` | group | – | `PROGRAM_EXPORT_STDIO_KINDS`, `PROGRAM_IMPORT_STDIO_KINDS` |
| `🏛️architect/🏛️program/🦀️.rs` | group | – | – |
| `🏭️process/🧊️process3d/…/🚪️io/📦️packages/🦀️rust/Cargo.toml` | group | `semio-s-artifact-stdio-dwg-geometry`, `semio-s-artifact-stdio-dwg-read`, `semio-s-artifact-stdio-dxf`, `semio-s-artifact-stdio-gltf-model`, `semio-s-artifact-stdio-semio-mesh-export`, `semio-s-artifact-stdio-semio-mesh-import` | `dxf`, `gltf`, `json`, `ply-rs`, `png`, `ruststep` and 8 more |
| `🏭️process/🧊️process3d/…/🚪️io/🦀️.rs` | group | `exchange`, `gltf`, `step`, `v1_0`, `v1_2`, `v2_0` and 27 more | `DEPENDENCIES`, `EXPORT_DWG_DIALECT`, `EXPORT_DXF_DIALECT`, `EXPORT_GLTF_DIALECT`, `EXPORT_OBJ_DIALECT`, `EXPORT_PLY_DIALECT` and 64 more |
| `🏭️process/🧊️process3d/🦀️.rs` | group | – | `23:s.process.process3d@1/*17:s.stdio.dxf@r12/*`, `23:s.process.process3d@1/*17:s.stdio.obj@3.0/*`, `23:s.process.process3d@1/*17:s.stdio.ply@1.0/*`, `23:s.process.process3d@1/*17:s.stdio.png@1.2/*`, `23:s.process.process3d@1/*18:s.stdio.gltf@2.0/*`, `23:s.process.process3d@1/*19:s.stdio.stl@ascii/*` and 21 more |
| `💠️lowpoly/💠️lowpoly/…/🚪️io/📥️import/🧩️deserializers/🖊️dwg/🔖️ac1024/✳️any/🦀️.rs` | group | – | `skipped` |
| `💠️lowpoly/💠️lowpoly/…/🚪️io/📥️import/🧩️deserializers/🧊️gltf/🔖️2.0/✳️any/🦀️.rs` | group | – | `animations`, `skipped`, `, document.skins.len()), (` |
| `💠️lowpoly/💠️lowpoly/…/🚪️io/🟦️.ts` | group | – | `LOWPOLY_IMPORT_FORMATS` |
| `💠️lowpoly/💠️lowpoly/…/🚪️io/🦀️.rs` | group | – | `v_r12`, `📤️export/🧵️serializers/🗿️artifacts/🖋️dxf/🔖️r12/✳️any/🦀️.rs`, `📥️import/🧩️deserializers/🗿️artifacts/🖋️dxf/🔖️r12/✳️any/🦀️.rs`, `dxf` |
| `💠️lowpoly/💠️lowpoly/…/🧬️schema/📸️snapshot/🦀️.rs` | group | – | `LOWPOLY_EXPORT_STDIO_KINDS`, `LOWPOLY_IMPORT_STDIO_KINDS`, `stdio.dxf`, `stdio.txt` |
| `📋️forms/📋️forms/…/🚪️io/📤️export/🧵️serializers/📊️csv/🔖️rfc4180/✳️any/🦀️.rs` | group | – | – |
| `📋️forms/📋️forms/…/🚪️io/📥️import/🧩️deserializers/📊️csv/🔖️rfc4180/✳️any/🦀️.rs` | group | – | `CsvIntoForms: expected a binary csv payload` |
| `📕️norm/⚖️en1990/…/🚪️io/🦀️.rs` | group | – | – |
| `📕️norm/🌍️en1997/…/🚪️io/🦀️.rs` | group | – | – |
| `📕️norm/🌬️din16798/…/🚪️io/🦀️.rs` | group | – | – |
| `📕️norm/🏋️en1991/…/🚪️io/🦀️.rs` | group | – | – |
| `📕️norm/🏛️en1992/…/🚪️io/🦀️.rs` | group | – | – |
| `📕️norm/🏭️vdi3805/…/🚪️io/🦀️.rs` | group | – | – |
| `📕️norm/📇️iso16757/…/🚪️io/🦀️.rs` | group | – | – |
| `📕️norm/🔩️en1993/…/🚪️io/🦀️.rs` | group | – | – |
| `📕️norm/🧩️en1994/…/🚪️io/🦀️.rs` | group | – | – |
| `📕️norm/🧱️din4108/…/🚪️io/🦀️.rs` | group | – | – |
| `📕️norm/🪶️en1999/…/🚪️io/🦀️.rs` | group | – | – |
| `🖍️draw/🖍️drawing/…/🚪️io/🦀️.rs` | group | – | `export_stdio_kinds`, `import_stdio_kinds`, `str` |
| `🖨️raster/🖨️raster/…/🚪️io/🏭️format-bridges/🦀️.rs` | group | `append`, `losses`, `mesh_tests`, `🧩️append/🦀️.rs`, `🧪️tests/🔀️mesh/🦀️.rs`, `🧾️losses/🦀️.rs` | `append`, `losses`, `mesh_tests`, `🧩️append/🦀️.rs`, `🧪️tests/🔀️mesh/🦀️.rs`, `🧾️losses/🦀️.rs` |
| `🗄️stdio/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🚪️io/📤️export/📦️packages/🦀️rust/Cargo.toml` | group | – | `ruststep`, `semio-framework-diagnostic`, `semio-s-artifact-stdio-dwg-snapshot`, `serde_json` |
| `🗄️stdio/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🚪️io/📤️export/🦀️.rs` | group | – | `COMPOSERS`, `CONVERSION`, `ENTRIES`, `Noticed`, `Stdio`, `byte_tests` and 22 more |
| `🗄️stdio/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🚪️io/📥️import/🦀️.rs` | group | – | `COMPOSERS`, `CONVERSION`, `ENTRIES`, `Noticed`, `Stdio`, `declare` and 12 more |
| `🧱️block/Cargo.toml` | group | – | `🔨️modules/🔀️exchange/📦️packages/🦀️rust` |
| `🧱️block/◻️2d/…/🚪️io/📤️export/📦️packages/🦀️rust/Cargo.toml` | group | `semio-framework-diagnostic`, `semio-s-artifact-stdio-semio-drawing`, `semio-s-artifact-stdio-semio-drawing-export`, `semio-s-artifact-stdio-semio-drawing-pdf-export` | `semio-framework-diagnostic`, `semio-s-artifact-stdio-semio-drawing`, `semio-s-artifact-stdio-semio-drawing-export`, `semio-s-artifact-stdio-semio-drawing-pdf-export` |
| `🧱️block/◻️2d/…/🚪️io/📥️import/📦️packages/🦀️rust/Cargo.toml` | group | `semio-framework-diagnostic`, `semio-s-artifact-stdio-pdf`, `semio-s-artifact-stdio-semio-drawing-import`, `semio-s-plugin-block` | `semio-framework-diagnostic`, `semio-s-artifact-stdio-pdf`, `semio-s-artifact-stdio-semio-drawing-import`, `semio-s-plugin-block` |
| `🧱️block/◻️2d/…/🚪️io/📦️packages/🦀️rust/Cargo.toml` | group | – | `acadrust`, `lopdf`, `png`, `roxmltree`, `semio-s-artifact-stdio-zip` |
| `🧱️block/🖐️5d/…/🚪️io/📤️export/📦️packages/🦀️rust/Cargo.toml` | group | `semio-s-plugin-block-exchange` | `semio-s-plugin-block-exchange` |
| `🧱️block/🖐️5d/…/🚪️io/📥️import/📦️packages/🦀️rust/Cargo.toml` | group | `semio-s-plugin-block`, `semio-s-plugin-block-exchange` | `semio-s-plugin-block`, `semio-s-plugin-block-exchange` |
| `🧱️block/🖐️5d/…/🚪️io/📦️packages/🦀️rust/Cargo.toml` | group | – | `gltf`, `ply-rs`, `png`, `semio-s-artifact-stdio-zip`, `semio-s-plugin-block-exchange`, `stl_io` and 1 more |
| `🧱️block/🖐️5d/…/🚪️io/🦀️.rs` | group | – | `mesh_files`, `🧪️tests/🧊️mesh-files/🦀️.rs` |
| `🧱️block/🧊️3d/…/🚪️io/📤️export/📦️packages/🦀️rust/Cargo.toml` | group | `semio-s-plugin-block-exchange` | `semio-s-plugin-block-exchange` |
| `🧱️block/🧊️3d/…/🚪️io/📥️import/📦️packages/🦀️rust/Cargo.toml` | group | `semio-s-plugin-block`, `semio-s-plugin-block-exchange` | `semio-s-plugin-block`, `semio-s-plugin-block-exchange` |
| `🧱️block/🧊️3d/…/🚪️io/📦️packages/🦀️rust/Cargo.toml` | group | – | `gltf`, `ply-rs`, `png`, `semio-s-artifact-stdio-zip`, `semio-s-plugin-block-exchange`, `stl_io` and 1 more |
| `🧱️block/🧊️3d/…/🚪️io/🦀️.rs` | group | – | `mesh_files`, `🧪️tests/🧊️mesh-files/🦀️.rs` |
| `framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🧪️tests/🎨️paint-space/🦀️.rs` | group | – | – |
| `✒️writer/✒️writer/…/🧬️schema/💡️inferences/📦️packages/🦀️rust/Cargo.toml` | hand | `pack`, `semio-s-artifact-stdio-semio-text-model` | `semio-s-artifact-stdio-semio-text-model` |
| `🌀️procedural/🧊️generation3d/…/👁️viewer/📦️packages/🦀️rust/Cargo.toml` | hand | `semio-framework-async-macros`, `semio-s-artifact-procedural-3d-examples` | `semio-s-artifact-procedural-3d-examples` |
| `🌀️procedural/🧊️generation3d/…/🚪️io/📦️packages/🦀️rust/Cargo.toml` | hand | `semio-s-artifact-stdio-dxf`, `semio-s-artifact-stdio-png`, `semio-s-artifact-stdio-step` | `semio-s-artifact-stdio-png` |
| `🌊️flow/🌊️flow/…/✏️editor/🎭️modes/🧬️generate/🦀️.rs` | hand | – | – |
| `🌍️gis/🏔️gisterrain/…/🚪️io/💾️binary/📸️snapshot/📦️pack/🦀️.rs` | hand | `decode_native_snapshot`, `encode_native_snapshot` | `decode_native_snapshot`, `encode_native_snapshot` |
| `🌍️gis/🗺️gismap/…/🚪️io/💾️binary/📸️snapshot/📦️pack/🦀️.rs` | hand | `decode_native_snapshot`, `encode_native_snapshot` | `decode_native_snapshot`, `encode_native_snapshot` |
| `🌍️gis/🗺️gismap/📦️packages/🦀️rust/Cargo.toml` | hand | `semio-s-artifact-stdio-semio-table-model` | `semio-s-artifact-stdio-semio-table-model` |
| `🎥️shooting/🎥️shooting/…/✏️editor/📋️manifest/🦀️.rs` | hand | `Aufnahmen`, `angle.number`, `assetIds.textList`, `asset_id`, `ax.number`, `ay.number` and 23 more | `copyActiveShot`, `delete,backspace`, `dropShots`, `duplicateSelection`, `exportActiveShotPdf`, `exportAllShotsPdf` and 44 more |
| `🏛️architect/🏛️program/📦️packages/🦀️rust/Cargo.toml` | hand | `pack`, `semio-s-artifact-stdio-semio-base`, `semio-s-artifact-stdio-semio-document-snapshot`, `semio-s-artifact-stdio-semio-graph-snapshot`, `semio-s-artifact-stdio-semio-model-snapshot` | `semio-s-artifact-stdio-semio-base`, `semio-s-artifact-stdio-semio-document-snapshot`, `semio-s-artifact-stdio-semio-graph-snapshot`, `semio-s-artifact-stdio-semio-model-snapshot` |
| `💠️lowpoly/💠️lowpoly/…/✏️editor/🎮️commands/📤️media/🦀️.rs` | hand | `scene_mutations`, `pub` | `export_drawn`, `export_loss_label`, `export_notice`, `handle_in_view`, `import_notice`, `parsed_mutations` and 4 more |
| `💠️lowpoly/💠️lowpoly/…/✏️editor/🎮️commands/📤️media/🧪️tests/🔬️unit/🦀️.rs` | hand | `).expect(`, `).expect_err(` | `Objektnamen`, `losses_become_one_localized_notice`, `plan.dxf`, `test-seed`, `{message}`, `übersprungen` and 7 more |
| `💠️lowpoly/💠️lowpoly/…/✏️editor/📋️manifest/🦀️.rs` | hand | `Ebenenindex`, `axis.text`, `camera.perspective`, `faceIds.integerList`, `field.text`, `groupId.text` and 11 more | `Farbeimer`, `Hexcode`, `Ikosphäre`, `Texturgröße`, `Transform`, `Transformieren` and 44 more |
| `💠️lowpoly/💠️lowpoly/…/🚪️io/🧪️tests/🔬️unit/🦀️.rs` | hand | `).expect_err(`, `../🧫️fixtures/hostile.json`, `a_face_with_too_many_corners_is_refused_before_it_is_triangu`, `a_glb_chunk_longer_than_the_file_is_refused`, `a_smaller_paint_texture_keeps_its_size`, `an_archive_is_not_unpacked_beyond_its_budget` and 19 more | `).expect_err(`, `../🧫️fixtures/formats.json`, `author-a`, `author-b`, `edited.json`, `every_export_names_what_its_format_does_not_hold` and 30 more |
| `📋️forms/📋️forms/…/✍️answering/🦀️.rs` | hand | ` => Value::Object(object.into_iter().filter(¦(name, _)¦ *nam` | `also_here`, `calculated`, `peer_name`, `piped_question`, `selected_by`, `settle_step` and 7 more |
| `📋️forms/📋️forms/…/✏️editor/🌉️args-bridge/🦀️.rs` | hand | – | `Some`, `committed`, `showResponses` |
| `📋️forms/📋️forms/…/✏️editor/🎭️modes/📝️blueprint/🪟️windows/▶️try/🦀️.rs` | hand | – | `:{steps}}}`, `CHECKED_ROWS`, `SEEN_BYTES`, `Some`, `answer_file`, `answered_values` and 37 more |
| `📋️forms/📋️forms/…/✏️editor/🎮️commands/↩️reset-try/📦️packages/🦀️rust/Cargo.toml` | hand | `semio-framework-artifact-playbook-playbook` | `semio-framework-artifact-playbook-playbook` |
| `📋️forms/📋️forms/…/✏️editor/🎮️commands/✏️patch-step/🦀️.rs` | hand | – | – |
| `📋️forms/📋️forms/…/✏️editor/🎮️commands/❓️add-question/📦️packages/🦀️rust/Cargo.toml` | hand | `semio-framework-io-base64` | `semio-framework-io-base64`, `semio-s-artifact-forms-forms-commands-exchange` |
| `📋️forms/📋️forms/…/✏️editor/🎮️commands/❓️add-question/📦️packages/🦀️rust/🪞️mirror/🦀️.rs` | hand | `rename_step_title` | `rename_step_title` |
| `📋️forms/📋️forms/…/✏️editor/🎮️commands/🎛️patch-question-options/🦀️.rs` | hand | – | – |
| `📋️forms/📋️forms/…/✏️editor/🎮️commands/📥️import-table-file/🦀️.rs` | hand | – | – |
| `📋️forms/📋️forms/…/✏️editor/📋️manifest/🦀️.rs` | hand | `Bewertung`, `Dateiname`, `Direction`, `E-Mail`, `Einzelauswahl`, `Formulardatei` and 118 more | `Bewerbung`, `Bewertung`, `E-Mail`, `Einwilligungserklärung`, `Einzelauswahl`, `Formulardatei` and 94 more |
| `📋️forms/📋️forms/…/✏️editor/📦️packages/🦀️rust/🦀️.rs` | hand | – | – |
| `📋️forms/📋️forms/…/✏️editor/📦️packages/🦀️rust/🪞️mirror/🦀️.rs` | hand | `apply_import`, `cancel_import`, `clipboard`, `duplicate_blocks`, `duplicate_step`, `move_blocks` and 8 more | – |
| `📋️forms/📋️forms/…/✏️editor/🕹️play-app/🦀️.rs` | hand | – | – |
| `📋️forms/📋️forms/…/✏️editor/🗣️terminology/🦀️.rs` | hand | `Bewertung`, `Matrix`, `Rangfolge`, `Ranking`, `Rating`, `Telefonnummer` and 26 more | `Abgerundet`, `Akzentfarbe`, `Automatic`, `Automatisch`, `Bewertung`, `Bildbeschreibung` and 81 more |
| `📋️forms/📋️forms/…/✏️editor/🧪️tests/🔬️unit/🦀️.rs` | hand | `definition`, `description`, `.into(), block_id: `, `.into(), title: `, `.into(), to_id: `, `.into()], direction: Some(` | `contact`, `description`, `importForm`, `language`, `replace`, `.into()), value: Some(` and 7 more |
| `📋️forms/📋️forms/…/✏️editor/🧵️retained-commands/🦀️.rs` | hand | `Exporting answers` | `backup_export` |
| `📋️forms/📋️forms/…/🚪️io/📊️tables/🦀️.rs` | hand | `allowOther`, `appearance`, `form_page_loss`, `stepCondition`, `Beschreibung, Begrüßungsseite, Dankeseite und Einstellungen `, `Beschreibung, Begrüßungsseite, Dankeseite und Einstellungen ` and 6 more | `'{cell}`, `SCORE_COLUMNS`, `answer_file`, `expression`, `forms.answers`, `guard_cell` and 6 more |
| `📋️forms/📋️forms/…/🧬️schema/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/🦀️.rs` | hand | `json`, `v_ecma_376`, `v_rfc8259`, `xlsx`, `../../../../../../🚪️io/📤️export/🧵️serializers/🗿️artifacts/📕️`, `../../../../../../🚪️io/📤️export/🧵️serializers/🗿️artifacts/🔣️` | – |
| `📏️layout/📏️layout/…/✏️editor/🧱️create-layout-app/🦀️.rs` | hand | `enabled.boolean`, `field.text`, `frameId.text`, `handle.text`, `pageId.text`, `value.text` | `ACTIVE_PAGE`, `ALL_PAGES`, `Auflösung`, `Ersetzen`, `Format`, `Gruppe` and 133 more |
| `📖️playbook/📖️playbook/…/🚪️io/🔀️exchange/🦀️.rs` | hand | `allowOther`, `allow_other`, `appearance`, `option_rows`, `read_options`, `rules` and 4 more | `allowOther`, `allow_other`, `appearance`, `expression`, `rules`, `score` and 6 more |
| `📸️remodel/📸️remodeling/…/✏️editor/🎛️artifact-editor/🦀️.rs` | hand | `_owner`, `body_key`, `build_transient_store_one_item_preparation_factory`, `cursor`, `render_body`, `render_with_request_context` and 2 more | `PROVIDER`, `REMODELING_IMPORT_MAXIMUM_BYTES`, `RemodelingMeshFileJobFactory`, `RemodelingMeshFileProofs`, `RemodelingRetainedProofs`, `_owner` and 105 more |
| `📸️remodel/📸️remodeling/…/✏️editor/📜️manifest/🦀️.rs` | hand | `Bildnummer`, `Dateiname`, `Gesamtzahl`, `camera.orbit`, `codec.text`, `durationMs.number` and 21 more | `Abstand`, `Darstellung`, `Display`, `Distance`, `Einheit`, `Hochachse` and 158 more |
| `🔋️energy/🔋️model/…/🧵️simulation-session/🌦️weather/📚️sources/🦀️.rs` | hand | – | – |
| `🖨️raster/🖨️raster/…/✏️editor/📦️packages/🦀️rust/Cargo.toml` | hand | `semio-framework-async-macros`, `semio-s-artifact-raster-raster-io-formats` | `semio-s-artifact-raster-raster-io-formats` |
| `🖨️raster/🖨️raster/…/🚪️io/🏭️format-bridges/📦️packages/🦀️rust/Cargo.toml` | hand | `semio-s-artifact-raster-raster-mutations-layer-props`, `semio-s-artifact-raster-raster-mutations-layers`, `semio-s-artifact-raster-raster-mutations-pixels` | – |
| `🗄️stdio/📐️step/🏅️standards/🔖️ap214/🪆️subsets/🧱️base/🚪️io/📐️geometry/📦️packages/🦀️rust/Cargo.toml` | hand | `semio-framework-diagnostic`, `semio-framework-job` | `semio-framework-diagnostic` |
| `🗄️stdio/📐️step/📦️packages/🦀️rust/Cargo.toml` | hand | `semio-framework-diagnostic`, `semio-framework-job`, `semio-s-artifact-stdio-step-geometry` | `semio-framework-diagnostic`, `semio-s-artifact-stdio-step-geometry` |
| `🗄️stdio/🧿️semio/🔁️exchange/📽️deck/🎞️pptx/🦀️.rs` | hand | – | – |
| `🌎️hub/Cargo.toml` | hand | `base64_codec` | `semio-hub-nest`, `semio-hub-nest-apps`, `semio-hub-nest-nest2d-editor-app`, `semio-hub-nest-nest2d-registration`, `semio-hub-nest-nest2d-viewer-app`, `semio-hub-nest-nest3d-editor-app` and 14 more |
| `framework/🔨️modules/🛂️manifest/🧮️arg-schema/🧾️action-arg-definition/🦀️.rs` | hand | `../🤝️shared-arguments/🦀️.rs`, `Importbefehl`, `choice`, `fileImport`, `fileImportAccept`, `fileImportBytes` and 9 more | `pictureOriginalBytes`, `picture_original`, `Größengrenze für Originalbilder`, `Picture original byte limit` |
| `os/♾️infinite/📦️packages/🦀️rust/🦀️.rs` | hand | – | – |
| `os/🌉️mcp/🏠️workspace/🗂️guest-document-codec/🦀️.rs` | hand | `maximumInputBytes`, `refuse_oversized_document`, ` } else { `, `declared codec size ceiling`, `the '{schema}' document has {input_bytes} bytes; a codec cal` | – |
| `os/🏪️store/🔄️sync/🖥️native/🧪️tests/💾️durability/appends.json` | hand | `growthBytesMax` | – |
| `os/📡️spr/📜️history/🧬️schema/🦀️.rs` | hand | – | – |
| `os/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔶️core/🟦️.tsx` | hand | – | – |
| `os/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗄️shell-uri-documents/🟦️.ts` | hand | – | – |
| `os/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪪️hub-actor/🧬️schema/🔣️.json` | hand | `$schema`, `actor`, `actorOfSuccessor`, `additionalProperties`, `appId`, `case` and 25 more | `$schema`, `additionalProperties`, `appId`, `assignedActor`, `case`, `cases` and 19 more |
| `os/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧩️module-loader/🟦️.ts` | hand | `explained`, `turnFault` | `../🧺️handle-ui-intake/rejection.ts`, `explained`, `refusal`, `turnFault` |
| `os/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📤️turn-output/🌀️turn-result.rs` | hand | – | – |
| `os/🔌️plugin/⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/📦️document-archive-commands/🧪️tests/🪪️documentless/refusal-kinds.json` | hand | `answered`, `converted`, `kind`, `values` | – |
| `os/🔌️plugin/⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/📦️document-archive-commands/🧪️tests/🪪️documentless/🦀️.rs` | hand | `a_hundred_refused_previews_in_a_row_keep_one_instance`, `absentCommand`, `answered`, `answers`, `command.refused`, `converted` and 33 more | `a_hundred_refused_previews_in_a_row_keep_one_instance`, `absentCommand`, `answers`, `every_refusal_kind_of_the_fixture_is_an_answer_or_ends_the_i`, `expected_document_witness`, `frames_of` and 26 more |
| `os/🗣️dsl/✨️derive/🔣️mutation-authority.json` | hand | `💨️delete-gas`, `🧊️create-glazing`, `🫗️delete-glazing`, `🫧️create-gas` | `💨️delete-gas`, `🧊️create-glazing`, `🫗️delete-glazing`, `🫧️create-gas` |
| `framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json` | hand | `💨️delete-gas`, `🧊️create-glazing`, `🫗️delete-glazing`, `🫧️create-gas` | `💨️delete-gas`, `🧊️create-glazing`, `🫗️delete-glazing`, `🫧️create-gas` |
| `🀄️wfc/🧊️3d/…/✏️editor/🦀️.rs` | merge | `Dateiinhalt`, `Dateiname`, `payload`, `, semio_ui_locale::LocalizedLabel::native(`, `File Content` | `Export`, `Exportieren` |
| `🀄️wfc/🧱️grid3d/…/✏️editor/🦀️.rs` | merge | `Dateiinhalt`, `Dateiname`, `payload`, `File Content` | `Heftet die genannten oder ausgewählten Zellen an eine Kachel`, `Pins the named or selected cells to one tile, by default the` |
| `🌍️gis/🏔️gisterrain/…/✏️editor/🦀️.rs` | merge | `camera.any` | `eraser`, `export`, `grid-3x3`, `import`, `map-pin`, `paintbrush` and 7 more |
| `🌍️gis/🏔️gisterrain/…/👁️viewer/🦀️.rs` | merge | `declared_action_law`, `every_declared_action_has_a_handler` | – |
| `🌍️gis/🗺️gismap/…/✏️editor/🧾️manifest/🦀️.rs` | merge | `Objektart`, `camera.any`, `featureKind`, `field.text`, `position`, `positionsJson.text` and 4 more | `export`, `import`, `maximize-2`, `target` |
| `💠️lowpoly/💠️lowpoly/…/✏️editor/🕹️play-app/🦀️.rs` | merge | – | `build_config_store_owners`, `build_document_store_owners`, `config_store_owners_source_demands`, `document_store_owners_source_demands` |
| `💠️lowpoly/💠️lowpoly/…/✏️editor/🧵️retained-commands/🦀️.rs` | merge | – | `LOWPOLY_WORK_UNITS_PER_STEP`, `exportPaintTexture`, `importPaintTexture`, `loadPaintTextureRequest`, `paintColor`, `resizePaintTexture` and 2 more |
| `📋️forms/📋️forms/Cargo.toml` | merge | `package`, `workspace.dependencies.semio-framework-io-base64` | `workspace.dependencies.semio-s-artifact-stdio-semio-table-me`, `workspace.dependencies.semio-s-artifact-stdio-semio-value-me`, `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📂️import` |
| `📋️forms/📋️forms/…/✏️editor/🎮️commands/📂️import-form/🧭plan/🦀️.rs` | merge | – | `questions.csv` |
| `📋️forms/📋️forms/…/✏️editor/🦀️.rs` | merge | – | – |
| `📋️forms/📋️forms/…/🚪️io/📊️tables/🧪️tests/🧫️fixtures/🔣️.json` | merge | – | `formulas` |
| `📋️forms/📋️forms/…/🚪️io/🗜️archive-codecs/🦀️.rs` | merge | – | `schema` |
| `📋️forms/📋️forms/…/🚪️io/🦀️.rs` | merge | – | – |
| `📋️forms/📋️forms/…/🧬️schema/🔺️diff/📦️packages/🦀️rust/Cargo.toml` | merge | `semio-framework-value-ordered` | – |
| `📋️forms/📋️forms/🦀️.rs` | merge | – | – |
| `📐️cad/📐️cad/…/✏️editor/🧭️app-manifest/🦀️.rs` | merge | `)).describe(LocalizedLabel::native(`, `Differenz`, `Ebenenname`, `Fenster`, `Intensität`, `Modelldefinition` and 73 more | – |
| `📐️cad/📐️cad/…/✏️editor/🪟️editor-and-interaction-scope/🦀️.rs` | merge | `declared_action_law`, `every_declared_action_has_a_handler` | – |
| `📕️norm/📇️registry/🧬️contract/🖥️app-surface/🪟️manifest-and-media/🦀️.rs` | merge | `)]).describe(LocalizedLabel::native(`, `Amount`, `Betrag`, `Degrees`, `Drehen`, `Factor` and 71 more | – |
| `📸️remodel/📸️remodeling/…/✏️editor/📦️packages/🦀️rust/Cargo.toml` | merge | `semio-framework-async-macros` | `semio-framework-async-macros`, `semio-s-artifact-remodel-remodeling-cmd-view`, `semio-s-artifact-remodel-remodeling-mesh-edit`, `semio-s-artifact-remodel-remodeling-mesh-export` |
| `🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🧪️sim/🔚️close/🦀️.rs` | merge | – | `clear_samples` |
| `🔱️trinity/♻️rewriting/…/✏️editor/📋️manifest/🦀️.rs` | merge | `Automatic`, `Automatisch`, `Compact`, `Detail`, `Detailstufe`, `Kompakt` and 11 more | `Ausdruck`, `Expression`, `GranularityDefinition`, `INTERNAL`, `Regeltext`, `document-jack` and 54 more |
| `🔱️trinity/♻️rewriting/…/✏️editor/🕹️play-app/🦀️.rs` | merge | `declared_action_law`, `every_declared_action_has_a_handler` | `NOTICES`, `RewritingChildEditJobFactory`, `Self`, `admit_owned_mutation_batch`, `engagements`, `factory` and 13 more |
| `🔱️trinity/♻️rewriting/…/👁️viewer/🦀️.rs` | merge | `declared_action_law`, `every_declared_action_has_a_handler` | – |
| `framework/🔨️modules/🧵️job/⏱️context/🪟️facade/🦀️.rs` | merge | – | – |
| `os/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🔗️channel-adapter/🟦️.ts` | merge | `../../🏛️ShellHost/🌉️agent-artifact-route/📖️guest-calls/🟦️.ts` | `holdPluginRuntimeActor`, `pluginRuntimeActorSettled` |
| `os/🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs` | merge | `wait` | – |
| `os/🔌️plugin/🗃️document/🗄️document-archive-load/🧪️tests/⏳️stall-wait/🦀️.rs` | merge | `afterPause`, `cadenceUs`, `guestCreditUs`, `loop`, `no_single_pause_declares_a_witness_dead`, `number` and 7 more | – |
| `os/🔌️plugin/🦀️.rs` | merge | `declare_natural_open_extensions`, `scene_surface_within_credits` | `DocumentExtent`, `declare_natural_open_extensions` |
| `os/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs` | merge | `,\"history\":\"{digest}\"`, `,\"line\":{}`, `history`, `records`, `retire_refused_preview`, `sessions` and 6 more | – |
| `os/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs` | merge | – | – |
