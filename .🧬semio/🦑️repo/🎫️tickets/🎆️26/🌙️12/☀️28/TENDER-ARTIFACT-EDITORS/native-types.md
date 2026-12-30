# Position types and notes in the native Rust side

## Mapping

Same as [types-codecs.md](types-codecs.md). Rust reads and writes GAEB X80 to X87 (Provis, ALNGroupNo, ALNSerNo, Remark and PerfDescr as notes), ONLV (eventualposition, wahlposition, normalposition_einer_variante, zztabelle, NOTE-nnnnnn) and SIA CRBX, SIA set and E1S. The Semio companion carries what a standard cannot: codeless sections in GAEB and ONLV, and in ONLV "provisional with total" and the lost parts of combined types. ProvisAccpt Yes stays a commercial warning. Export refuses GAEB groups above 999 or variants above 9, and ONLV groups above 99 or variants above 9.

## Editor and viewer

The first table column is now an editable type cell. It accepts the displayed labels in English or German ("Note", "Alternative 1.2", "Base 1 · Provisional"). Changing to a note or section is refused while quantity or price is not zero, and clears the unit (a note also clears the code). Amounts of uncounted positions are shown in parentheses. The preview names types and notes and marks "not included in total". Totals count only counted positions.

Not covered: there is no separate "insert note" command, and the move and remove commands address rows by code, so they cannot address a note.

## Cross-check

`native-types-cross.sh` runs the Rust type tests, reads the Rust files with the TypeScript codecs, reads the TypeScript files with the Rust codecs and validates GAEB files of both sides with xmllint against the GAEB XSDs (place them in `🗑️generated/native-types/xsd` first; the copy used here was generated output and is gone). Last run: all reads equal, all 16 GAEB files valid. ONLV has no schema validation (no XSD here). Editor commands were not exercised in a mounted desktop session.

## Standalone suites (last run)

Rust, pinned nightly, `--locked --offline`: tendering 13, GAEB 48, ÖNORM 23, SIA 37, all passing. Node: descriptor, options and layout-plugin tests, 11 passing. `native-types-hub.sh` builds the Hub component.

## Hub component: all tests pass

All 53 tests pass, built from a scratch clone of the live tree of 2026-12-28 22:38 so that other work could not change files during the build. The framework was exactly the live one; the missing pieces that had blocked the build were merged by their owner that evening. `🧩️component/🔣️.json` and `🛂️.descriptor.semio` were regenerated from that build (`SEMIO_DESCRIBE_EMIT_DIR` with the `descriptor_is_fresh` test) and installed. The [independent profile checks](verify-native-profiles.py) pass on them.

The first run found one bug, now fixed: typing "Provisional" or "Alternative" into the type cell of a section or note silently turned it into a position. This is now refused unless "Item" is given too. The browser app was not affected.

Two framework edits were made while the tree was half updated. Their owner should check whether they are still wanted:

- `🧰️framework/🔨️modules/🧵️job/⏱️context/🪟️facade/🦀️.rs`: re-export `CALLBACK_TURN_FUEL_FLOOR`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🧾️store-replacement-vocabulary/🦀️.rs`: three-way merge of the held remote version into the local one.

The release component was then built from the live tree itself (366 MB before names are stripped, main core 173 MB) and run with [the guest verifier](verify-tender-wasm.mjs) (`--release --codec --mount --open --browser`). In Node 24 and Chrome it opened the Tendering, GAEB, ÖNORM and SIA editors with their Source, Positions and Preview windows, read and wrote one natural file each, and returned exactly the installed descriptor with 13 apps. The verifier's expected first table column is now "Type".

Not opened: the surrounding desktop shell. `repo dev playground tender react prototype` refuses to start because the fleet scheduler's `⚖️placement/🟦️.ts` is held by the replica in a version without `placementBookedMegabytesV1`. That file steers the running fleet, so it was left to its owner. Starting the variant's Vite configuration directly fails on the same import, so the shell cannot start before that merge.

## Layout export with the Layout plugin: verified

The Rust test `tender-exchange` passes: Layout's engine reads all four exports (plain, typed, graphic, unpriced) with unknown fields rejected, returns an equal document after writing and reading again, draws text on every page and finds no overset text in stories that sit in a single frame. Stories continued over several frames are not measured. Empty paragraph styles and `hash: ""` are accepted.

Layout's engine did not compile against the live framework. Fixed in its sources: the drawing plan no longer steps through the retired picture samples (`⚙️engine/🎬️scene/🧵️drawing`) and the text overlay states whether its paragraph is bold (`⚙️engine/🔤️text-edit`). In Layout's own workspace the engine then compiled, and `tender-exchange` and the eight text editing tests passed.

Still open in Layout and Draw, outside this ticket:

- `🔲️pixels/🖼️image/🧼️metadata` is held by the replica in an older version than Draw expects, so Draw and with it Layout do not compile in the live tree until its owner merges it. The clone used the other machine's version.
- Five drawing tests use picture fixtures without `mediaType`. The drawing graph test fails because Draw's `media_type()` allocates inside a step that must not.
- Three paragraph tests of the canvas laws and one card timing test fail, and four canvas tests ran longer than 25 seconds in a debug build. They could not be compiled before, so whether they ever passed is unknown.

`🧪️tests/layout-plugin.test.ts` keeps the fixture equal to the current export and passes.

## Registration

- Workspace: the four crates stay their own workspaces, so they build and test without the framework. No note was found saying this was decided, so that is an inference. Like the note and norm artifacts they are now in `[workspace.dependencies]` of `🌎️hub` (the component uses `workspace = true`) and in the `exclude` lists of the root and `✏️s` manifests. `cargo metadata --locked` passes for hub and for the four crates; it fails offline for the root and `✏️s` workspaces on uncached third-party crates (`utf_types`, `accesskit_atspi_common`).
- Definitions: one `composer` row per artifact kind claiming its own dialect. Artifact kinds declare their own format in `import_formats` and `export_formats`. Compiled and assembled in the component tests; the framework's registry tests were not run.
- Not declared, because the native code has no registered IO route for them: tendering to layout, PDF, `s.stdio.json` or `s.stdio.xml`, and any stdio import or export kind. Layout and PDF writers exist only in TypeScript.
- Schema document index: `📑️tender.json` already lists the only tender schema that lives in a `🧬️schema` folder. Nothing to add.
