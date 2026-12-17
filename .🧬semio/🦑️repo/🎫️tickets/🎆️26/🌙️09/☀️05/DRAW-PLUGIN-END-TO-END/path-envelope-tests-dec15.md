# Path envelope tests (Dec 15)

Module: `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📏️path-envelope/`

## Root causes and fixes

1. `🧪️tests/🟦️.ts` diagnostics test: the test split `Error.message` for path lines. A `RepoErrorV1` message is a machine line (`code key {json}`), never prose, so it found 0 lines. Test now reads `values.value` of the refusal. Test was wrong; implementation and Python oracle agree with the corpus (both already carry `temporaryUnitCharacters: 8`; the per-unit temps directory is kept).
2. `📐️budget/🟦️.ts` `trackedFilesV1` (`tracked-file-list-required`): `repo test-file` runs tests in a source snapshot (`~/.lv/o/*/s/repo`) that has no `.git`, so `git ls-files` failed. It now runs git in `SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT` (the live checkout) and falls back to the workspace; files are still filtered by existence in the snapshot.

## Results (`repo test-file`, run 20261215T150808075Z-89420-zt5pq7)

- `🧪️tests/🟦️.ts`: PASSED, 3 pass, 0 fail (was 2 pass, 2 fail).
- `📐️budget/🧪️tests/🟦️.ts`: 4 pass, 2 fail (was 0 pass, 1 error: all tests blocked by the git refusal).

## Remaining budget failures: genuine repository violations, not test defects

- Cargo budget: 4 outputs exceed 256 under the macos root, all in component zone: `semio-s-artifact-stdio-contract-editing-tree-view` (259 / 257), `semio-s-artifact-stdio-dwg-snapshot-objects-assoc` (257), `semio-s-artifact-stdio-xlsx-base-workbook-commit` (257). Fix is to shorten these package names; each is referenced from dozens of `Cargo.lock` files, `📋️build-owners.json` and fixtures. Not done: workspace-wide rename under concurrent edits needs a decision.
- Source paths: 58 files exceed 256 below the longest root, all copied source trees inside other tickets (`GET-BIM-PLUGIN-WORKING-END-TO-END/land-stage-r`, `.../cas-store`, `GENERATED-RECORD-CODECS-.../stage-grant-record`, `PROCEDURAL-3D-END-TO-END/dwg-retained-prepared`). They violate the rule against copying source into tickets. They belong to other tickets and are left untouched.
