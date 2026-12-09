# Graph reads and Cargo preparation: two systemic stalls removed (2026-12-06)

Machine: macOS, 16 GB, other agents building concurrently. Scratch material (before copy of the planner, measurement test, raw outputs) lives in `graph-and-cargo-preparation/` of this ticket; its `🗑️generated` folder is deleted at the end.

## 1. Cold project-graph read after every promotion of the sealed implementation

### Root cause (read from the code, not guessed)

The selected-scope read that serves `repo run <project>:<target>` publishes `selected/<scope>.json` beside a receipt `<scope>.authority.json`. The receipt names its producer as `loadedGraphModuleAuthorityV1.implementation` = sha256 over the bytes of 71 graph implementation files (`graphSelf` 18 + `graphAdditional` 53 of `🔐️authority/📋️sources/🔣️.json`) and is refused when that value differs (`buildGraphProducerAuthorityV1`, used at four places of `📥️load/🟦️.ts`: the sealed-only read, the receipt read, the receipt write and the fleet exchange of selected scopes). Every promotion of the sealed implementation that touches any of those 71 files therefore retires every published selected graph and every remembered receipt, although each receipt carries the source observations it was derived from and revalidates them (`buildGraphSourceFactsHoldV1`). The whole-generation path was already keyed by declared stamps and data digests only (`implementationDigestV1`: "never the bytes of code"), and the admission memo already by `graphAdmissionFormatHashV1` (admission modules plus the declared stamp of every inferrer); the receipt was the one key left on code bytes.

### Change

- `🏗️build/🕸️graph/🔐️authority/🟦️.ts`: `graphProducerStampV1({admission,generation,record})` and `loadedGraphProducerStampV1`: sha256 over the canonical JSON of the admission format hash (admission modules and every declared inferrer stamp), the `graph.generation` stamp and the `graph.record` stamp. `loadedGraphModuleAuthorityV1.implementation` is now this stamp. An edit that keeps every declared stamp (refactor, instrument, promotion) keeps all receipts and published selected graphs; a stamp bump is the declared way to retire them; each receipt still revalidates its own observations. Receipt schema (`📥️authority.json`), Rust mirror (`🦀️.rs`) and the four call sites are unchanged because the field keeps its name and shape (64 hex).
- The code-bytes digest of the 71 files stays as `loadedGraphImplementationRowsV1`, the rows every generation names.

### Tests

- `🔐️authority/🧪️tests/🪪️producer-stamp/` (`🟦️.ts`, `🔣️.json`, independent Python oracle `🐍️.py`): vectors equal the oracle; each moved part moves the stamp; an edit of a graph module the admission does not define keeps the admission format hash, an edit of one it defines or of a declared stamp moves it; the loaded authority is the stamp and a receipt carrying the old code-bytes digest is refused.

### What this does not change (honest limits)

- `graph-plan` memory: the reservation is the learned slice peak of the plan lineage (`learnedHostSlicePeakV1`, `recentSlicePeakV1`, 4.4 to 5.5 GB observed) and is not a configured number. A warm receipt hit does not start the inference that produces that peak, and the next samples lower the learned bound by the existing recent-peak rule. No policy constant was changed; a number for the effect needs a quiet machine and a promotion of this change.
- End-to-end timing of `repo run <project>:<target>` after a promotion was not measured: it needs `SEMIO_REPO_SEAL=promote` on a tree that peers keep half edited, which blocks every other agent while it runs. The check to run after the next promotion is in section 3.

## 2. Cargo preparation: exclusive lease, full roster walk, recipes rerun

### Root causes

1. `preparationPlan` bound every dependency through `members(owner)`: for a plugin workspace whose crates depend on framework crates, the repository workspace (about 700 literal members, about 23k directory entries) was inventoried to find one member, and its whole roster was hashed into the receipt (a peer adding any member invalidated every plugin receipt).
2. A named package of a large selected workspace was found through its full roster as well.
3. Every recipe of the closure ran on every build (`settle` always executed the child), then its custody was checked three times.
4. One exclusive lease `cargo-preparation:<checkout>` for all workspaces.

### Changes

- `🗂️workspaces/🦀️cargo/🟦️.ts` `preparationPlan`: `member(owner, manifest)` binds a package of a non-selected owner through `memberPlan` (the ancestry check the whole-owner walk is proven equal to, no listing) and the manifest name; a selected workspace with named packages binds them through `declaredPlan` (literal members, no listing) and falls back to the full roster only when that answers `undefined`. The result carries the reached packages per owner (`inventories`) and `ran` (recipes actually executed).
- `🛠️preparation/🧾️recipe-memo/` (new, schema `🧬️schema/🔣️.json`): finished recipe observations are remembered beside the receipts, keyed by checkout and recipe; the plan serves a remembered observation through an `optional` `current` operation (inputs and outputs hash as observed) and runs the recipe when that fails for any reason except a concurrent edit or a stale implementation. Retained (playground cut) preparations never use it.
- `🛠️preparation/🟦️.ts`: `cargoPreparationResourceV1(root, manifest, lock)`: the lease belongs to the workspace owning the selected manifest (the repository workspace keeps `cargo-preparation:<checkout>`), so builds of different workspaces never queue behind each other. A workspace pass holds the checkout shared, then its workspace (shared or exclusive); a shared hold never counts as hold-and-wait in the lease order. A recipe that must run escalates once to the checkout exclusively (recipes write sources other workspaces read), releasing everything first. A pass whose recipes were all served from memory finishes under the shared lease; the `.recipes` marker now means "the last pass ran recipes", not "the closure has recipes".
- The batch (retained playground, `withPreparedCargoDependencyBatchV1`) still holds the checkout exclusively across its callback; that is the remaining long holder and blocks all passes. Per-workspace batch custody needs recipe upgrade handling and was not done.

### Measured (synthetic repository, same code before and after; `measure-preparation.ts`)

Synthetic repository, 700 members (before = whole-roster binding, `graph-and-cargo-preparation/cargo-before.ts`; after = live module; median of 3):

| Case | Before | After |
| --- | --- | --- |
| Nested workspace, whole (3 crates, 2 root deps) | 77 ms, 2912 physical operations, 32 listings, 703 roster rows | 4 ms, 48 operations, 2 listings, 7 rows |
| Nested workspace, named package | 77 ms, 2912, 32, 703 | 4 ms, 48, 2, 7 |
| Nested leaf | 1 ms | 1 ms |
| Root workspace, named package (measured at 300 literal members in the test, the measurement ran with a glob roster that falls back) | 70 ms, 2891, 30, 700 | 16 ms, 588 operations, 0 listings, 1 row |

Real checkout, `repo cargo -- metadata --offline --manifest-path <sourcing windows extension>/Cargo.toml` with `SEMIO_CARGO_PREPARATION_TIMING=1` (code of this change): the plan inventoried 2 members (the selected workspace) and finished in 9.95 s for a closure of 514 manifests (first closure row 6.9 s of cold file reads), instead of inventorying about 700 root members. The command itself took 449 s wall, of which 151 s or more were spent queued for `cargo-preparation:<checkout>` held exclusively by a peer `dev playground sourcing` batch (the retained batch still takes the checkout exclusively, see Open), 73 s source snapshot, 120 s edit-health wait.

### Tests

- `🗂️workspaces/🦀️cargo/🧪️tests/🪶️scoped-preparation/`: language-agnostic corpus `🔣️.json`, independent Python oracle `🐍️.py`, Cargo's own `metadata --no-deps` closure as third-party oracle; asserts the reached packages equal the closure, zero directory listings of the repository workspace, a named root package bound through the declared member.
- `🛠️preparation/🧪️tests/🧾️recipe-memo/`: round trip, torn, foreign and oversized files answer nothing, a held observation is served without a run, a moved one runs the recipe, a live batch observation is never optional.
- `🛠️preparation/🧪️tests/🔒️workspace-lease/`: resource name vectors (`🔣️.json`); a build of one workspace completes while a peer holds the custody of another, two builds of one workspace serialize.

## 3. Test outcomes

- New: scoped-preparation 4 pass (Python oracle and Cargo `metadata --no-deps` agree), recipe-memo 3 pass, workspace-lease vectors 2 pass, workspace-lease overlap 1 pass (two workspaces overlap, same workspace and checkout holder serialize), producer-stamp 4 pass (Python oracle). All via `repo test-file`. `repo typecheck` of all changed and new files: passed.
- Existing, same run: nested-owners 4, declared-selection 8, lock-replan 1, custody batch 3, authority 1, registry-reads 7, admission-memo 17, selected-exchange wiring 3: pass.
- Follow-up run (final code, `repo test-file`): cargo `queued-preparation` 1 pass, cargo `📥️original-control` 13 pass, preparation `📥️original-control` 13 pass, cargo `🧪️tests/🟦️.ts` 19 pass, cargo `🎛️preparation` 4 pass (5 files, 0 failed). `🪜️escalation` was only a law without a `test` import, so no suite rule matched; it now imports `test` and is run by `test-file`: 1 pass.
- Causes of the earlier reds: (a) the resolver child path in `captureCargoPreparationProgramV1` had been resolved below the prepared root for every call, so fixture roots without the program failed with "Module not found" and closed the original admission (every later test then failed as "Original process admission closed"); only a retained cut resolves below the cut, any other root runs the real program; (b) the implementation pin hid source edits of the programs under test: custody now exempts only inputs owned by the implementation roots (`cargoPreparationImplementationOwnedV1`), the cut check skips tooling-owned inputs other than the recipe script; (c) the private repository of a test was placed below the snapshot lane and so mapped to the live checkout ("reached the live repository store"): `privateRepositoryParentsV1` now maps the checkout through `frozenOriginOfV1`; (d) the original-control wrapper test bound a renamed function (`runRepositoryCargoTestsV1`) while the library calls `runNativeCargoTestsV1`; (e) `publishCargoWorkspaceMemberships` parsed the root manifest 5 times (limit 4) after a duplicate-entry pre-check was added: the manifest parse is now memoized by exact text (16 entries).

## 3b. Preparation reads and verifies inside the cut it runs in

Root cause of `Retained recipe output differs from held cut` and `Preparation bytes differ from captured cut`: recipe scripts read live inputs through `BundleScript.originalRoot` while their outputs were written into the cut overlay. Fix: `Script.preparationRoot` (the planner root from `SEMIO_WORKSPACE_ROOT` while `SEMIO_CARGO_PREPARATION_ACTIVE` is set, otherwise `originalRoot`) and `preparationCheckoutPath`; the entity-kinds generator, the graph manifest generator, the hub stdio and remodel recipes use them; the other recipes already used `repoRoot` or the environment root. Regression: `🔨️modules/🏃️process/🧭️routing/🧪️tests/🧱️preparation-root` (live and cut differ; recipe resolves the cut, a non-recipe script keeps the live root): passes.

## 3c. Batch lease

`withPreparedCargoDependencyBatchV1` takes the repository resource shared plus the exclusive per-workspace resources of its rows (all-or-nothing, nonblocking, queued wait on the blocked resource, retry) and escalates to the repository exclusive lease only when a recipe must run (`CargoPreparationExclusiveV1(commit, repository)`), so the checkout lease is no longer held exclusively across the callback.

- `repo typecheck` of the final changed files could not complete: the tool failed on a peer's concurrent edit (`Cannot find module '../../📖️texts/🟦️.ts'` from `📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts`); the earlier typecheck of the phase-1 files passed, the phase-2 edits were validated by the passing runs above.

## 4. Open

- A launcher-side witness (`cargoPreparationWitnessHoldsV1`) still answers only closures without recipes; a closure with recipes is planned (milliseconds) and each remembered recipe is proven current, which may spawn the program resolver per resolution batch. Covering recipes in the witness needs a bytes-only custody check without the resolver and is a trade-off of the custody design, not done here.
- After the next promotion: `repo run @semio-tech/sourcing-extension-windows-rust:test` should show `[graph-retry]` free receipt hits and, with `SEMIO_CARGO_PREPARATION_TIMING=1`, `[cargo-preparation]` phase rows with `inventory` items equal to the reached packages instead of about 700.
