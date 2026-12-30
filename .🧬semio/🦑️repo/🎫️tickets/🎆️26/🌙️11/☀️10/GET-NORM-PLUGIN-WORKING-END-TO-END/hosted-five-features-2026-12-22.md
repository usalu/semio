# Five features per Norm route in the served app

## What is written (unexecuted in a browser)

Suite `✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/`.

- `🏃️driver/🔁️features/🟦️.ts`: one driver for edit, infer, export, undo/redo; open is the existing shell and picker path. Runs in en and de.
- `🧫️fixtures/🔣️features.json`: one row per route (field, old, new, check, expected result, fixture source). Closed schema `Features` in `🧬️schema/🔣️.json`.
- `🧪️tests/🟦️features.ts`: static tests plus one served test per route, imported by `🧪️tests/🟦️.ts`.

Export format is the same for all routes: the shell command "Export Document" (`.semio-archive`). The export is proven by the app reading it: a fresh page opens the same example, runs "Import Document…" with the downloaded archive and must show the edited value and result. No byte search is used. Reason: the archive's parent pack is the genesis snapshot (`print_document_pack` writes `vcs.genesis.pack()`), the edit is in the op log, norms have no committed record spec for the TypeScript pack reader, and their op encodings differ (JSON, DSL tags, hand-written binary).

Edit value: the driver reads the shown old value and derives the display unit factor (a power of ten), so rows hold stored SI values.

Trace selectors: `matchesSelectorV1` is the twin of the Rust `matches_check_selector`; both are tested against `⚖️compliance/🧭️spec-trace/🧪️tests/🔬️unit/🔣️selectors.json`.

## Expected results

13 routes take status and utilisation from a norm outcome row. din4108 and din16798 only echo the edited n50 (computed = input, unverifiedBasis); no mutation on their picker document has a check-outcome row.

Fixture needed from each of the two, on the picker document (`demo`, `compliant-office`):

1. A mutation fixture `🧪️tests/🧫️fixtures/🧬️mutations/<kind>/✅apply/🔣️.{before,after,mutation}.json` that changes one field which has an inspector control.
2. A check-outcome row on its `after.json`: check id, status, utilisation (not an informative echo of the edited field), with a value different from the row on `before.json`.
3. The check reachable by a spec-trace selector, or its en and de title.

## Graph planning (run 12: 66 min, not finished)

Log `.cache/f/runs/20261222T021444184Z-49677-sgxzv0/output.log`.

- What plans: the graph service admits the file inventory of the whole tree for the slice: 172,898 source observations, 2.8 million verified memo rows, 54 owner checks done, 17 owner checkpoints durable when cancelled.
- Why it did not converge: the worker needs 3.4 GB and more, got 2.7 to 2.9 GB, was cut smaller through all six steps and then ran alone; other writers keep invalidating observations.
- Why this task is the worst case: `accept-release-norms` has 46 `dependsOn` targets across the workspace.

Shortest regular way that skips it (not tried):

1. Bring the prerequisites up to date one target at a time (`repo run <target>`, small slices, durable checkpoints), the Rust parts with `repo cargo`.
2. Run the script directly, which plans no graph: `repo ./🏢️semio-tech/🎡️play/🔨️modules/📦️site/📜️script.ts build`, then `repo ./🏢️semio-tech/🎡️play/🔨️modules/🧪️e2e/📜️script.ts test-release-norm-routes` for the browser cases against the published release. Repeat only the second command after a test fix.

To verify first: that a direct script run gets `buildMode=release` (`requireNormReleaseV1`), and which of the 45 build prerequisites the release pipeline does not build itself. The run reads the live tree instead of a source snapshot, so it is a diagnosis run, not the final acceptance proof.

## Test run state (2026-12-22)

- Contract test `🧪️tests/🟦️features.ts`: 8 pass, 15 skipped served tests, 0 fail (run 20261222T095111973Z-74710-4xrliq).
- `repo typecheck --local` on the driver and the test: passed, 0 errors in the two files (run 20261222T095900878Z-21296-80jikx; 5 stale generated outputs used as they are).
- Not executed: the served tests, and the Rust selector test with the two added vector rows.
- `g1-m08-647`: `repo test-file` hangs in `repo tools verify chromium` (open/nanosleep loop holding `holds/readers.lock`).
