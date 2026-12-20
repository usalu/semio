# Unit-cache ledger relocation and the stale elastic status test (round 7)

## 1. The declared area `unit-cache` follows the funded compiler lane

### Before
`unit-cache` was a nested area of the `rust` partition (`.cache/b/r/m/u`). On macOS compiles use the funded lane `~/.l/<4 hex>/x/p-<8 hex>/m/u`, so `repo cache status` measured the old image and `repo cache gc` reclaimed it, never the lane.

### Declared layout (one schema source, no compat path)
- Ledger schema (`⚡️caching/💾️storage/🧾️ledger/🧬️schema`): new `$defs.funded` (`platforms` = `["darwin"]`, `parent` = a budget partition id) as an optional field of an area, bilingual description.
- Ledger policy: `unit-cache` keeps `partition: rust`, `directory: u` (every other platform, devcontainer included) and declares `funded: {platforms: [darwin], parent: darwinCompilerParent}`. The parent is the short-root partition `x/p` of the budget policy; the lane is its funded child sibling `x/p-<key>`, mounted root `m`.
- Substrate schema (`🍎️substrate/🧬️schema`): the child key domain was a literal in code, now `childKeyDomain: "darwin-compiler-substrate"` next to `childKeyCharacters` 8. Key = first 8 hex of SHA-256 of `domain NUL parent-directory`.
- Semantic closure (`readCacheLedgerV1`): a funded area is nested, has a directory, names another partition and that partition is placed below the short root.

### Resolution per platform
- TS: `darwinFundedCompilerChildKeyV1` / `darwinFundedCompilerChildDirectoryV1` (`🍎️substrate/📍️layout/🟦️.ts`, also used now by `repositoryFundedDarwinCompilerPlacementV1`, so lane quote and ledger cannot drift). Ledger: `cacheAreaImageDirectoryV1` (lane on a funded platform, the partition directory otherwise), `cacheFundedImageDirectoriesV1`, `cacheAreaDirectoryV1` (new optional `platform`, `environment`), `cacheAreaHomeV1` checks the attach state of the image that holds the area.
- Rust twin (`📋️status/🚚️funded/🦀️.rs`): the same derivation from the same schemas (short-base `select_parent` through the shared module, `semio-framework-hash`, the sibling crate). `observe::partitions` now observes a set of image directories instead of partition names; remainder areas subtract only siblings of the same image. Dead `Area.recreate` field removed.
- Linux, Windows and the devcontainer keep `.cache/b/r/m/u` (tests: platforms `linux`, `win32`).

### Status and gc
- `repo cache status`: the runner keeps the state of an image per image directory, so the lane is observed as its own image; `createCacheImagesV1` takes the funded lane directories (`funded`) so lane reads run under its shared lease.
- `repo cache gc`: `cargoIncrementalReclaim` works on `cacheCargoImageV1` (the lane on darwin when `repositoryQuotedDarwinCompilerPlacementV1` has a quote, else the rust partition at its authored directory). `collectRustImageV1(<lane>/m)` then runs the native collector, sessions and `collectIdleLanesV1(<lane>/m/u)`, which removes idle lanes only through the pool's `removeIdleLaneV1` (publishes bindings and receipts first), the same owner the headroom relief uses. A not yet born lane answers `imageAbsent`; the old rust image is no longer a gc target for the unit cache (no compat path).
- Live check (read only, this machine): the real ledger resolves `unit-cache` to `~/.l/3f08/x/p-16c1dec9/m/u` and a deep report measured 4.74 GB, 120358 entries, within its 24 GiB budget.

### Tests
- `🧾️ledger/🧪️tests/🚚️funded-lane.test.ts` (4 pass) with fixture `🧫️fixtures/funded-lane.json` and Python hashlib/pathlib oracle `🐍️oracle/🚚️funded-lane.py`: six cases (checkout, snapshot lane naming the live root, relative live root, longest account, linux, win32), the ledger, the oracle and the committed expectation agree; closure refusals.
- `🧹️cache-gc/🧪️tests/🚚️funded-status.test.ts` (3 pass): status measures the lane (deep) and not the rust partition on darwin, the readers cover the lane, `cacheCargoImageV1` per platform.
- Rust `semio-framework-repo-cache-status --lib`: 13 pass; two new tests read the same fixture as the TS test (`the_unit_cache_lives_in_the_funded_lane_on_darwin_and_in_the_rust_partition_elsewhere`, `a_funded_lane_is_observed_as_its_own_image_...`).
- Existing: ledger suite 18 pass, lane layout 8 pass, cache-gc suite 35 pass.

## 2. The test that did not compile (`ELASTIC`)
`📋️status/🧪️tests/🦀️.rs::an_elastic_image_inside_its_rule_is_no_recreate_pending` referenced `ELASTIC`, `ElasticRange` and `elastic_size_admitted`, removed together with the `elastic` section of the budget policy in commit 95907161be5b (images are now sized by `hostSharePercent` and `minimumBytes`; the status writes `recreate: false` for every partition, in Rust and TypeScript). The test was left behind, so the whole test target failed to compile (E0425).

Fix against the current API: replaced by `a_host_sized_image_below_its_declaration_is_no_recreate_pending` (real scratch workspace, receipt below and equal to the declared capacity, `build_report`, the row and both languages of the rendered report never carry `note.recreate`). The TypeScript twin `a derived partition whose image was born smaller...` in `🧹️cache-gc/🧪️tests/🟦️.ts` asserted the removed `recreate: true` and failed the same way; it now asserts the current contract.

## 3. Items not caused by this work
- `📏️capacity/🧪️tests/♻️pressure/🟦️.ts`: "Rust cache envelope disagrees with repository total budget" appeared once between tests (`repositoryCacheBudgetV1` line 98 via `requirePrivateRepositoryWorkspaceV1`). It did not recur in three further runs and a reproduction of the budget sizing in the same fixture (declared 103 GB, pinned 10.3 GB at 40 GiB pinned host free) agrees with `repositoryStrictStorageV1`. The relocation changes neither the partition capacities nor the strict storage envelope. Mechanism: the budget keeps a host-fitted capacity only if the candidate budget validates (`catch{}` keeps the declared one) while the strict storage always uses the pinned capacity, so a transient host state (free space while the install ran) can make them disagree. Run directly with bun the file fails differently and always: its test needs a script process envelope (`Original parent Script process invocation required`), it must run through `repo test-file`.
- `🧹️cache-gc/🧪️tests/🟦️.ts`: "a store over its quota with a declared dedupe place..." fails on `declared.dedupe` missing `dependencies`/`j` (machine policy); unrelated, red before.

## 4. Not verified
- `repo typecheck --local --no-importers` of the seven touched TypeScript files was cancelled by the memory warden (pressure raised, 120 s wait limit); the files run under bun (all suites above), but no compiler verdict exists yet.
- `repo test-file` of the pressure test could not promote a sealed snapshot on this loaded machine (exit 130/75), so the `disagrees` item stays observed once, not reproduced.
- The installed `repo` must be reinstalled before `repo cache status` and `repo cache gc` show the lane (the coordinator's install).
