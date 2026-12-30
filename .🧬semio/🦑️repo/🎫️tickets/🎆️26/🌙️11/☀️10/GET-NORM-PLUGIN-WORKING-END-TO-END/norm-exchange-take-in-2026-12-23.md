# Import/export (g1-m21) without the IO rework (g1-m17): state 22:56, 2026-12-23

## Is the split possible

Structurally yes: g1-m21's norm files carry no IO-rework symbol, and the editor changes against the frozen tree are only exchange lines. Whether it compiles on the frozen framework and stdio is not proven: 11 files of the exchange crate do not exist yet, so their API use cannot be read, and nothing was built.

## Take (36 files, `norm-exchange-frozen-files.txt`)

Scratch overlay: `/private/tmp/claude-501/s/630522798485/scratchpad/twinj-exchange-overlay` (not written to `~/norm-frozen`). Norm `Cargo.toml`: live without the IO member (31 lines added against frozen).

## Open before it can go in

1. Missing: `🔀️exchange/🧮️leaves` and the 10 `🔀️exchange/🚪️io/**` serializers.
2. Held (diverged, our version stays in live): the editor `🦀️.rs` of DIN 4108 and ISO 16757; without their `INPUT_SCHEMA` neither compiles against the new trait. Needs a merge.
3. `📤️exchange-commands/🧪️tests/🤝️acceptance` is compiled into live-editor and uses csv, calamine, lopdf, zip, which live-editor does not declare (only the exchange crate, as dev-dependencies).
4. Offline: `calamine` and `lopdf` are not in the cargo home of the builds; a lock update with `--offline` fails until they are fetched (a download, needs a yes). csv, zip, quick-xml are there.
5. Locks: norm workspace and each of the 15 artifact workspaces need `update --workspace` (the norm build script refits them).
6. stdio and framework: frozen is from 14:38; 478 files of the exchange crate's source closure differ from live and 176 are absent (`closure-exchange.txt` in the scratchpad), mostly changes before 21:45 that are not part of this feature. Do not copy them; only if the serializers name something frozen lacks. Two stdio semio files (document and image `🚪️io`) were touched by g1-m21 and are not needed until proven.

## For both reworks

Additionally: norm `🚪️io` crate, `⚖️compliance/🦀️.rs`, every artifact root `🦀️.rs`, `🚪️io/🦀️.rs` and io `Cargo.toml`, the mesh export of VDI 3805 and ISO 16757, framework `🚪️io` (route, io mechanism, native snapshot) and the stdio IO files of g1-m17. That is a framework move, so it belongs to the next full freeze.

## State 2026-12-24 02:10 (replaces "Open before it can go in" and the frozen framework count above)

All read and compared, nothing compiled. The booked names check (300 MB) was stopped after the free memory fell to 49 %; the result below comes from a light name and signature comparison of my own (`twinj-watch/resolve.py`, `signatures.py` in the session scratchpad).

### Complete?
- The 11 files are there; the exchange crate mounts no file that is missing. Every outside name it and the editors use exists in the live tree. Nothing is missing for the feature.
- Overlay `scratchpad/twinj-exchange-overlay` rebuilt: 50 files, none with IO-rework marks; list in `norm-exchange-frozen-files.txt`. Norm `Cargo.toml`: live without the IO member (31 lines added against frozen).

### DIN 4108 and ISO 16757 editors
Scratch copies in `scratchpad/twinj-take-in-editors/`: they are the current live files (merged at 22:59). Against the frozen tree they differ only in the exchange lines; both are in the overlay. The replica still reports both as held (re-detected 01:54, local = our merged content), so the merge does not leave this machine until the user lifts the hold.

### Framework and stdio on the frozen tree
One file, not 478: `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🏗️construction/🦀️.rs` (one added block: `XlsxTextSheet`, `text_sheets`, `build_text_xlsx`; needs nothing else). All other functions and types used have the same signature in frozen. It is in the overlay. A new full freeze is not needed for import/export. Limit: names and signatures were compared, not types behind them or behaviour; the first compile decides.

### Tests without calamine and lopdf (nothing downloaded)
A cargo feature does not help: optional and dev dependencies must be in the lock even when off. Clean fix until the user decides: leave both out of the two manifests and remove only the code that names them.
- `🔀️exchange/📦️packages/🦀️rust/Cargo.toml`: dev-dependencies `calamine`, `lopdf`.
- `🎛️live-editor/📦️packages/🦀️rust/Cargo.toml`: the two optional lines and `dep:calamine`, `dep:lopdf` in `compliance-testing`.
- `🔀️exchange/🧪️tests/🔬️unit/🦀️.rs`: tests `xlsx_is_read_by_calamine`, `pdf_is_read_by_lopdf` (10 of 12 remain).
- `📤️exchange-commands/🧪️tests/🤝️acceptance/🦀️.rs`: the calamine arm (XLSX) and the lopdf arm (PDF).
Works without them: JSON (serde_json), CSV and TSV (csv 1.4.0), DOCX (zip 6.0.0 + quick-xml 0.39.4), all round-trip and import laws. XLSX can get zip + quick-xml as its outside reader (to be written); PDF then has no outside reader. csv, zip 6 and quick-xml are in the local cargo registry; their transitive crates are not verified, `cargo update --workspace --offline` will show it. This is a change to shared source: make it only when the take-in starts.

### Take-in, after the large runs
1. Copy the overlay into the frozen tree. 2. Apply the four removals above (or download first). 3. Update the locks of the norm workspace and the 15 artifact workspaces offline. 4. `cargo check` of the exchange crate, then live-editor, then one editor test build.

### IO rework (g1-m17)
By files complete except one: `✏️s/🔌️plugins/📕️norm/🚪️io/🧪️tests/🔬️exactness/🦀️.rs`, named by `[[test]]` in the norm io `Cargo.toml`. Both mesh exports and the framework text-overlay lines have arrived. Not compiled. Still waits for the next full freeze.

## Install script (2026-12-24 02:12; replaces "Take-in, after the large runs")

`sh exchange-install.sh --check | --go | --back`, in the window after the small runs, before the large runs. --check is green; --check, --go and --back were rehearsed on copies (`EXCHANGE_REHEARSAL`): --go wrote 126 paths including 16 locks, --back left no difference in any byte.

### What --go does
- 66 files (`norm-exchange-frozen-files.txt`): 65 change the frozen tree, 25 of them new. 14 snapshot modules are new in the list: their `*_IMPORT/EXPORT_STDIO_KINDS` belong to import/export.
- Contents come from live at the moment of the call, so later work of the norm sessions goes in. Filtered: norm `Cargo.toml` (no 🚪️io member), the two manifests and two test files without calamine and lopdf. Live is not written.
- Shield: `norm-foreign-overlay.py` loses the marks `INPUT_SCHEMA`, `norm_exchange`, `norm-exchange`, `_IMPORT_STDIO_KINDS` and forgets the set aside copies of 15 editors and 14 snapshot modules (43 files). It still keeps out 15 artifact roots, 15 `🚪️io/🦀️.rs`, 15 io `Cargo.toml` and the 2 mesh exports.
- `norm-shared-sync.only` gets the shared norm files of the list that go in unfiltered; the five filtered files stay off it, so the sync holds them back.
- `update --workspace --offline` for the norm workspace and the 15 artifact workspaces; a failure rolls everything back.
- Refuses: queue limit not 0, a run or typecheck on the frozen tree, a frozen file differing from `exchange-install.base.json`, from a norm sync and from the new content, IO rework marks, or a changed shape of the filtered tests.

### Not tested
XLSX and PDF against a second reader: waits for the user's yes to the download of calamine and lopdf. No own XLSX reader is written.

### Unproven
- Nothing is compiled. `norm-typecheck.sh` cannot check it: it compiles only a norm's own crates, the exchange crate and live-editor are shared, and the build folder holds no library of stdio csv, tsv, xlsx, docx, pdf, csv or zip. After --go it can check the model crates (the snapshot change), for example `sh norm-typecheck.sh en1990 model`.
- First proof after --go: `cargo check` of `semio-s-plugin-norm-app-surface-live-editor` on the frozen norm workspace through `repo cargo` (builds the stdio crates), then one editor test build.
- No test of the feature has run; the four marks' files are compared by name and signature only.
- A new `norm-frozen-sync.py freeze` would bring live's calamine and lopdf lines and the IO member back.

## 06:01, g1-m16's rework
- Its norm part is `color: None` in `🏷️overlays` and `🫧️lane-overlays`; neither is among the 66 files, and both are off `norm-shared-sync.only`. No g1-m16 path is in the take-in; `--go` cannot carry it. Frozen framework files are not taken except the stdio xlsx construction, which g1-m16 did not touch.
- Shields: `norm-foreign-overlay.py` and `exchange-install.py` now mark `World3dMarker { … color:`; `--go` also refuses when another machine wrote a file of the take-in after the last green `--check`.
- g1-m21 changed two files of the take-in since 02:12 (report, CSV serializer: compile fixes; the new csv import path exists in frozen). `--check` is green on that state.
