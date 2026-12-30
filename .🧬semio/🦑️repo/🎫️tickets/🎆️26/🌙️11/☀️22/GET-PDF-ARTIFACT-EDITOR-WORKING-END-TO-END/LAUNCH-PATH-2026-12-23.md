# 🚀️ PDF 1.7 editor playground launch path, 23 Dec 2026

## Causes and fixes

1. `Unknown playground variant: stdio-pdf-1-7`: the plugin catalog withholds descriptors built for app channel 25 while the host is 26. Fix: regenerate `stdio` and `stdio-pdf`.
2. Describe failed on the channel crate (4021 active lines). Fix: the presence roster is its own crate `semio-os-channel-presence` (`🧰️framework/…/📡️spr/🧵️channel/👥️presence-roster`).
3. Describe failed with "Store content must lie inside the workspace": publications under the declared machine state were refused. Fix: `storeContentPathV1` in `📚️library/🏗️build/🧾️store-receipt/🟨️.mjs` (and `🟨️.d.mts`, `☁️fleet-content/🟦️.ts`) accepts the workspace and its declared machine state, still nothing else. Test: `⚡️caching/📦️artifacts/🧪️tests/🪞️receipt`.
4. `semio-plugin-document-media` was 439 bytes over. Fix: `semio-plugin-media-refusal` (`…/🔌️plugin/🎞️media/⚠️turn`).
5. More crates of the closure were over the source boundary. Carved:

| Crate that was over | New crates | Carved by |
|---|---|---|
| pdf-fonts | pdf-cff | launch |
| pdf-mut-family-11 | pdf-import-graph | launch |
| xlsx-base-vocabulary | xlsx-base-array-anchor | launch |
| xlsx-base-mutations | xlsx-base-plan-support | launch |
| pdf-page-editor | page-editor-edits, -interaction, -panels | content agent |
| pdf-page-editor-base | page-editor-paint, -redaction | canvas agent |
| pdf-native-save | native-save-graph, -append | save agent |

The members of the new crates are in `📖️pdf/Cargo.toml` and `📕️xlsx/Cargo.toml` (each its own Cargo workspace), rows in `📋️build-owners.json`.

6. Describe died while planning with "Exact captured closure worker readiness required": the graph closure-read child was started without `SEMIO_CONTENTS_DIRECTORY` and without publishing its source contents. Fix: `📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/📡️session/🟦️.ts`, then promoted with `SEMIO_REPO_SEAL=promote repo`. No new test; covered only by the describe that followed.
7. The component then built, and `describe()` trapped: viewer `s.stdio.pdf@1.7/*#viewer` declared cancellation proofs while `PdfReaderCommand` declared no `TOOL_JOB_IDS`. Fix in `…/🫧️transient/🔭️reader/🦀️.rs`. A source scan of all 14 proof providers of `stdio` found no second case.
8. Describe history after the fixes: `lp-describe7` (16:04) was refused by the storage gate before compiling (7870 MiB predicted, 6071 free in the image); the gate fix is build-speed's. `lp-describe8` reuses the captured copy with `--snapshot-root /Users/ueli/.l/3f08/c/68730fa55cce`; Cargo's unit hashes depend on the copy's path, so a new copy path recompiles almost everything.

## Describe copy

`list-live-vs-copy.py <copy>` lists what differs between the live tree and a captured copy. A describe with `--snapshot-root` compiles from the copy without comparing it to the live files, and writes the descriptors into the live tree. The copy is held with `holdCheckoutSnapshotV1` against a `sleep` process (needed while free disk is below the 20 GiB prune floor).

## Assembly law

`pdf-assembly-law-test.patch` (not applied yet: sources are frozen until the launch has its copy) adds `🧩️extensions/📘️pdf/🧪️tests/⚖️assembly-law/🦀️.rs`. A diagnostic form of it passed on 2026-12-23 (`lp-assembly-pdf2`: 20 apps and the whole plugin); the patch's own form has not been compiled.

## Served (2026-12-23 19:47)

`http://127.0.0.1:52049/?plugin=stdio-pdf-1-7` (answers HTTP 200; the page was not opened in a browser by the launch worker). Route:

1. `repo components describe stdio stdio-pdf --profile prototype --snapshot-root <copy>` writes both descriptors (app channel 26).
2. The same command with `--facet browser` publishes the two browser modules where a live launch reads them; on the same copy and lane it compiled nothing (1425 units reused).
3. `sh launch-pdf-held.sh live` (no source cut). `check-staged-components.ts` shows beforehand whether both modules match the live sources. It built only the shell's wasm modules, about 12 minutes.

A launch with `--source-cut` would have compiled the components again at a new path. `LAUNCH-REUSE.md` holds for that route only.

## Not verified

- Behaviour of the served editor and viewer in a browser.
- `pdf-assembly-law-test.patch` in its own form; the reader `TOOL_JOB_IDS` fix has no test of its own beyond the assembly check.
- The closure-read fix in `📡️session/🟦️.ts` has no test.
- `🏗️store-receipt` and `☁️fleet-content` tests (bazel is not provisioned).
- The other stdio plugins still have channel 25 descriptors.

## Checks

| Check | Result |
|---|---|
| Source boundary, all workspaces incl. `🌎️hub` (`measure-crate-boundaries.ts`) | nothing over in the PDF closure |
| `cargo check` wasm32-wasip2 of both hub components | pass |
| `cargo check` of the carved xlsx crates and mut-family-11 | pass |
| Receipt test `🪞️receipt` | 3 pass |
| Channel `presence-owner` test | pass |
| `semio-os-channel-tests` | 102 pass, 2 fail (archive decoding allocation bounds, untouched, not checked whether older) |
| Media `⚠️turn` TS test | 9 pass, 1 fail (unexpected `instance_operation_owner` field, not from the carve; the new owner test passes) |
| `store-receipt` and `fleet-content` tests | not run: bazel is not provisioned on this host |

## Tools in this folder

`measure-crate-boundaries.ts` (all crates, or the closure of given manifests), `list-crate-sources.ts` (per file), `check-pdf-workspace.py` (members, lock, path dependencies), `carve-*.py` (one-shot, already applied).

## Still open

- Over the source boundary outside the PDF closure: `semio-os-mcp-plugin-runtime`, `semio-s-artifact-fem-3d-editor-visual-job`, `semio-s-artifact-puzzle-2d-mutations`.
- Within 3 % of the boundary: see the `ABOVE97` list of the scan (for `xlsx-base-mutations`, 255 kB of 262 kB).
- 73 other plugin descriptors are still at channel 25.
- Unit tests of the four launch carves were not run (compile only).
