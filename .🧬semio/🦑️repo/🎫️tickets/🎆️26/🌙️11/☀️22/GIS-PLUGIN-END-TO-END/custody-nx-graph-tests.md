# Custody, Nx Graph and Bun Workspace Test Triage

Library root: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/`. All runs via `repo test-file` (snapshot at `~/.lv/o/3f08/s/repo-N`, no `.git`).

## Results

| File | Before | After |
|---|---|---|
| `🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🧪️tests/🟦️.ts` | 3 fail | 5 pass, 0 fail |
| `🗂️workspaces/🟦️bun/🧪️tests/🟦️.ts` | SKIPPED (not verified) | 100 pass, 0 fail, runs (not skipped) |
| `⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🧪️tests/🟦️.ts` | 16 pass, 31 fail | 27 pass, 20 fail, NOT green (see below) |
| `🏗️build/🔬️test-file/🧰️needs/🧪️tests/🌿️tracked-checkout/🟦️.ts` | n/a | 3 pass |
| `🏗️build/🔬️test-file/🧰️needs/🧪️tests/🔒️checkout-laws/🟦️.ts` | fails | still fails, pre-existing, unrelated (see Task 3) |

## Task 1: custody (green)

No config drift. Both causes were stale tests.
- Oracle: esbuild's metafile suffixes import-attribute inputs with ` with { type: 'json' }`; the product's file list has plain paths. Fix in `🧾️custody/🧪️tests/🔭️oracle/🟦️.ts`: strip the suffix, dedupe.
- Error test: the product throws a catalog-coded `RepoErrorV1` (code `invalid`, key `workspaces.cargo.cargo-preparation-recipe-finished-without-publishing-its`, values `{recipe}`); the English text lives in `🗂️workspaces/📖️texts/🔣️.json` (en, de). `invalid workspaces.cargo…` is the machine-coded message. The test now asserts code, key, values and the rendered en/de text via `handleTextV1`.

## Task 2: nx graph (partially fixed, root causes)

Fixed (hermetic environment):
1. Reached live store: tests used `process.cwd()` as repository root, tripping "A test reached the live repository store of the checkout". Now `repository.root` (private workspace) and `testCheckoutRootV1()` for source reads; six source-reading tests moved to `repository.invoke(..., {arguments:["tools","setup","all"]})`.
2. Sizing: `privateRepositoryWorkspaceV1` pins host-free bytes at 40 GiB, but committed portable fixtures assume 200 GiB (nx 1.5 GiB, products 24 GiB). Verified by a pin sweep. New `portableSizingTestV1` pins 200 GiB per test and restores.
3. Cascade: one failed tracked operation closes the shared Original, so most of the 31 were `OriginalAdmissionClosed` follow-ons. The expired narrower pool reentry test declared a rejection, but `ResourceLoanDeadlineExhaustedV1` is a caller answer and no longer closes the Original; the stale declaration was removed.
4. Child scripts (`📥️purpose/📜️script.ts`, `📥️store/🟦️.ts`): watcher child ordering (probe before refusal, malformed-directory check in its own fixture run); pressure child pins sizing (24 GiB, fixture `hostFreeBytes`); pool retirement allows owner `repository:nx-namespace`; foreign-allocation error now lists owner, kind, phase.

Remaining 20 failures, root causes found but not fixed:
- Product/schema layout inconsistency (primary). Storage enforces funded native children as siblings `<partition>-<hash>` (`nativeStorageSiblingHashV1`, `nxGraphNativeImageDirectoryV1`, `nxGraphNamespaceDirectoryOfNativeV1` throws "Exact funded Nx native sibling required"). But the maintenance planner (`readNxGraphCurrentMaintenanceIntentV1` in `⚡️caching/…/🔌️nx/📦️graph/🟦️.ts`), graph schema `NativePolicy.directory = "native"`, and the committed fixture `🧪️tests/🔣️.json` (326 paths `/workspace/.cache/b/n/m/<hash>/native`) still use the nested layout. Evidence: "administrative caller orders fixed Source dispatch" fails with that sibling error, and `funds an isolated pool` with `exact-original-parent-child-allocation-required-at ... no funded child`. I tried migrating planner plus fixture to siblings: the planner then agrees with the fixture, but the intent oracle/test and observation checks regress (26 fail vs 20), so I reverted both. A complete fix needs a coordinated product decision (planner, schema, oracle, fixture) in files others edit concurrently (product file modified during this session); it was not attempted.
- Tail failures after "administrative caller" (entire artifact, fixed artifact command ordering, standalone closed entry, ... retained inactive image) are mostly the Original-closure cascade from that first failure.
- ALL parent pressure child: the capacity refusal at `refusedNextBytes` does not occur (observed nx fs 920 MiB, free 405-585 MiB depending on the fixture bytes), and the child also waits up to 89 s for machine admission; needs resizing of the fixture against a pinned sizing, not just a pin.

## Task 3: tracked-checkout condition

Detection is correct, not wrong. `trackedCheckoutV1` (`🏗️build/🔬️test-file/🧰️needs/🟦️.ts`) requires the root to be the top of its own git work tree and the index to track the policy file; the policy marks the condition `checkoutOnly`. `repo test-file` runs against a snapshot with no `.git`, so the condition is unmet by design; the live checkout does satisfy it (verified directly). Making detection pass for snapshots would run index-reading tests where no index exists.
Fix: make the bun workspaces test hermetic and drop the condition.
- `🗂️workspaces/🟦️bun/🧪️tests/🟦️.ts`: the generated-output-names-ignored test now builds a temp dir with a copy of the checkout `.gitignore` plus `git init -q`, runs `git check-ignore` there, removes it in `finally`. A second stale test (coded error `workspaces.bun.current-authored-installation-scope-required`) was updated like the custody one.
- `🏗️build/🔬️test-file/🔣️.json`: removed the `tracked-checkout` entry for that file.
- Checkout-laws test still fails only for `🎛️dashboard/🧪️tests/🎮️registry/🟦️.ts`, which declares `tracked-checkout` but is not detected as an index-reading runner file; unchanged since Dec 9, pre-existing, not touched.

## Files changed
- `🧾️custody/🧪️tests/🟦️.ts`, `🧾️custody/🧪️tests/🔭️oracle/🟦️.ts`
- `🔌️nx/📦️graph/🧪️tests/🟦️.ts`, `🔣️.json` (adds `pressure.hostFreeBytes`, `childFiles[0].bytes` 230686720), `📥️store/🟦️.ts`, `📥️purpose/📜️script.ts`
- `🗂️workspaces/🟦️bun/🧪️tests/🟦️.ts`, `🏗️build/🔬️test-file/🔣️.json`
- No product code changed (planner experiment reverted). Debug instrumentation removed.

## Sibling layout completed in one pass (2026-12-15)

Authority: the product layout (`.cache/b/n-<tool20><ns20>`, mount `n-<hash>/m`, namespace descriptor stays under `.cache/b/n/m/nx/graphs/...`).

Consumers moved to the sibling layout:
- Planner target directory (`readNxGraphCurrentMaintenanceIntentV1`), observation checker (`inside` accepts a sibling mount), publication capacity (`nativeShard` arithmetic removed), `NativePolicy.directory` removed from the schema.
- Publication helper stops (`repositoryGraphMaintenanceFixtureV1`) now include every image directory.
- Disk recovery native shards (`partition`/`child` policy, sibling scan via `nativeStorageSiblingHashV1`) plus their sidecar and volume-facts test strings.
- Test infra: store, purpose script (pressure child cleanup), funded, retirement, sizing, funding fixture, oracle program and SQL offsets, sibling refusal cases, budget child model.
- Fixture `🧪️tests/🔣️.json`: 449 paths converted, producer text sizes/shas recomputed, graph partition numbers moved to the 200 GiB pin (12 GiB), retained-inactive leases image moved to the 64 MiB leases partition.

Other causes found while turning the suite green (not layout):
- `NxGraphCapacityExhaustedV1` and the watcher refusals are now `CallerAnswerV1`, so the deliberate refusals no longer close the shared Original.
- Pressure and watcher children rethrow their captured refusal after recording proof (the child contract needs the refusal as its primary); the parent no longer compares the child wire/deadline exactly (the owned runner projects a fresh child deadline) and reports the child stderr when no receipt exists. Pressure sizing: pin 28 GiB, child 400 MB, refused next 520 MB.
- Domain-maintenance tests: run first (later tests birth the shared private repository's images at the 40 GiB pin and the portable fixtures need unborn images); read the maintained library copy of `👷️graph-purpose` instead of the stale ticket copy; image receipt mock gains `bootSession` and `ancestry`; helper port root is the private repository; transaction lease call takes `root`.
- `publishNativePlatformProtectedMaintenanceLeafV1` now refuses `exact-payload` on win32 (the witness binding is posix only; the SQL oracle already demanded it).
- Registry: removed the wrong `tracked-checkout` declaration for `🎛️dashboard/🧪️tests/🎮️registry/🟦️.ts` from `🔬️test-file/🔣️.json`.

Results (before to after): nx graph 27 pass / 20 fail / 1 skip to 46 / 0 / 1; native-shards 6/1 to 7/0; sidecar disk-recovery 12/0, volume-facts 4/0, sibling 4/0, sizing 3/0 unchanged; funded 3/7 to 7/3; funding 3/1 unchanged; checkout-laws failing to 2/0.
Open: funded `old-format committed shard...`, `failed funded child retirement...` (Exact recovered creator record required) and funding `protected-reserved-absent` are funding-journal logic, not layout.

## Funded and funding failures closed (2026-12-15)

Root causes (both stale tests, no product change):
- Funded `old-format committed shard...` tested legacy support (a previous 64 MiB funding format re-birthed on open); CLAUDE.md forbids legacy support, so the test is deleted together with its now-unused imports. It also mutated the shared `NativePolicy` const and rewrote the journal and sidecar, and asserted a single `.native-birth-*` sidecar in `.cache/b`, which with the sibling layout is shared by every child (it saw 2). Its failure left the shared private repository damaged, which caused `failed funded child retirement...` (`Exact recovered creator record required`) and the unnamed hook failure as follow-ons. Without it the retirement test passes unchanged. Policy-digest staleness stays covered by the funding fixture case `previous-format-policySha256` (status `stale`).
- Funding `protected-reserved-absent` had a request byte-identical to `orphan-reserved-unborn-releases-its-charge` (reserved, unborn, same owner and parent) but expected `protected`. The product and the SQL oracle both define that as `orphan`, which the later case covers; the contradictory fixture case is removed from `🪙️funding/🔣️.json`.

Files: `🔌️nx/📦️graph/🧪️tests/🏦️funded/🟦️.ts`, `🔌️nx/📦️graph/🧪️tests/🪙️funding/🔣️.json`.

Results: funded 7/3 to 8/0 (7 + the mapping-writer test; old-format test removed), funding 3/1 to 4/0, nx graph 46/0 unchanged, sizing 3/0, sibling 4/0, native-shards 7/0 unchanged.
