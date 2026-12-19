# Remaining Red Tests After the Short-Root and Image Removal Changes

All six groups green under the pinned bun (`SEMIO_LANGUAGE=en`, 32 pass, 0 fail across the files below).

| Test | Verdict | Root cause and fix |
| --- | --- | --- |
| lock-settle "only completed workspace settlements renew watchdog progress" | code never implemented | `settleSnapshotCargoLocksV1` never called the watchdog. It now calls `noteScriptProcessProgressV1` after every completed root (changed, unchanged, memoized); failed and cancelled roots do not. |
| 7 `compiler-placement` rows plus `host-fit` (2) and `host-share` (1) | test drift (compiler-placement), code drift (guard) | `requirePrivateRepositoryWorkspaceV1` demanded every partition directory inside the private workspace; the darwin compiler lane is now at `~/.l/<4hex>/x/p` (`placement: "short-root"`). The guard accepts a directory below the short root of the private workspace and refuses a short root shared with the checkout. `compiler-placement` modelled the removed nested image route (`openRepositoryDarwinRustPartitionV1`, no `lstatSync` port); the harness and fixture now model `openExistingNativePlatformImageV1(options,"mounted")` and the unborn refusal before any lease is opened. |
| plan-preflight "repo run plans the preflight right after the task set is known" | real product gap | The hook documented in `acceptance-preflight.md` was never in the nx backend. `🔌️backend/🟦️.ts` now runs `runPlanPreflightV1` in phase `plan.preflight` after `selectBuildTasksV1` and before `withStoreReceiptsV1`. |
| plan-preflight derived reclaim port | schema drift | Ledger `collect.admission: "evict"` was never declared, so no derived area existed. Schema gained `collect.admission` (bilingual description), TS type `CacheCollectV1.admission`, and `compile-cache-rust` (derived per source hash, LRU) declares it. The test uses that id instead of the vanished `published-products`. Rust reads only `collect.units` (no `deny_unknown_fields`), so the twin agrees. |
| `refusal-source.test.ts` | schema drift | Message `laneGrowthPhysicalRefused` (host-bound limit: host volume free bytes, no declared volume) was missing in the unit-cache schema; added in en and de. SQLite oracle agrees. |

No product bug needed a blocker beyond the preflight hook above, fixed in place.

## Not mine, still red (seen while running the neighbours)
- `ledger/🧪️tests/🟦️.ts` (3): `run-records` area missing in `🎚️machine/🔣️policy.json` (another agent's uncommitted edit) and no ledger area for partition `darwinCompilerParent` (short-root change).
- `lock-settle/🧪️tests/concurrency.test.ts`: imports `snapshotCargoInputV1`, not exported (another agent's work in flight).
- Budget directory run: `growth-command.test.ts` misses `holder-census.json`; several image-era tests (`persistent state`, `manual Rust retirement`, `reset progress`, producer lifetime) fail on removed image behaviour.

## Sweep of ledger, lock-settle and budget directory (second pass)

Green (pinned bun, `SEMIO_LANGUAGE=en`): every file in `ledger` (18 + 16 + 10 + 8 + 3 + 3 + 2 + 1 + 9 tests), `lock-settle` (4 + 12), the Rust crate `semio-framework-repo-cache-elastic`, and the budget files `tests/🟦️.ts`, `directory-reader`, `host-fit`, `host-share`, `receipt-read`, `platform-projection`, `tests/📏️volume`, `♻️reclaim`, `🤲️producer`, `reset/tests` (persistent-opening, manual-existing, linked-reset, 🟦️.ts), `reset/🎯️lane`.

| Item | Verdict | Change |
| --- | --- | --- |
| ledger `run-records` | policy lost the area | area `run-records` (carved out of `fleet-state`, owner `run-record`, 8 GiB = disk-recovery `maximumBytes`) re-added; native root cap 768 MiB to 8.75 GiB; machine `defaultTotalBytes`, weights, README (EN/DE) and build guide numbers recomputed. |
| `darwinCompilerParent` has no ledger area | test drift | short-root partitions live below host root `~/.l/<hash>` (covered by `source-snapshots`); the test now expects checkout-placed partitions only and asserts the host pattern. |
| ledger: `.snapshot-leases`, elan writer, runtime door, fleet progress, model DE text | policy/test drift | `source-snapshot-leases` area re-added (staged in an old ticket, never applied); elan writer points at the existing project file; law test follows `📍️path/🟦️.ts`; progress stage is `<area>-N-entries-N-MiB`; DE README uses `german()`. |
| lock-settle `snapshotCargoInputV1` and `snapshotLockConcurrencyV1` | code gap | both implemented (input predicate pre-filters the file list; concurrency funded by the live host grant, 1 without). |
| budget: removed image behaviour | tests removed | graph-successor/growth, holder census, growth diagnostic, reserve, products backend selection, busy image, frame boundary, mounted reader, single-compiler, format, stale receipt, single-pass, ensure-image, regrow, headroom and envelope (dead code and tests), inactive-reset capsule tests, registered product-lane target test. |
| budget: `openRepositoryCachePartitionAttemptV1` | code gap | host-commitment guard for `darwinCompilerParent` restored (5th parameter). |
| reclaim | code drift | dead `policy.elastic`/`policy.reclaim` reads replaced by the schema rule and `RUST_RECLAIM_PRESSURE_FREE_BYTES_V1`; `pressure.json` rows regenerated for the 1 GiB floor. |
| budget tests: host free bytes | non-hermetic | `tests/🟦️.ts` pins an ample host so results do not flip near 100 GiB free. |
| Rust oracle `the_oracle_cases_of_the_typescript_module_hold` | policy shape | rule moved into `📄️oracle.json`; crate passes. |
| producer test | fixture clobbered | `🔣️.json` was overwritten for another test; own fixture `exclusion-order.json`. |

### Still red (not fixed)
- `ledger/🧪️tests/⚖️law/🌐️native`: sources name undeclared native homes (`rustc-ice`, `rustc-gate`, `first-open`) and the obsolete `.cache/x` lane scope; needs ledger areas from their owners; second test times out under load 95.
- Budget files that fail on other agents' removal in flight (symbols absent, many extracted-function `ReferenceError`s, or `Original parent Script process invocation required`, i.e. they need `repo test-file`): `opening/🧪️tests/🟦️.ts`, `📐️layout` (2), `🛣️lane-root`, `♻️elastic-charge`, `🏪️store` tests (`🟦️`, phase, required, queued, reservation `🟦️`/regrow/recovered), `📤️publication` tests (native-build, prepared-worker, anchor, roles, setup, retirement), `🕸️graph/📏️headroom` tests, `🧩️images`, `🧭️root`, `🧪️tests/📥️parent`, `reset` profiles/signal/recovery/wait (timeouts at load 95). Each needs a keep-or-delete decision after the image removal lands; `nativeDirectoryRefreshAgeV1` went missing from `native-build/…/📏️usage` mid-session and broke several files transiently.
- Leftover of the removed `retire-product-lane` command: target `cache-retire-product-lane` in `reset/📋️project.json`, schema const `ProductLaneRetirement`, and the failing `build/⌨️command/🧭️selection` product-lane test plus the bootstrap image-recovery fixture.
- Dead schema `$defs` in `reset/🧬️schema` (Capsule, Intent, ...).

## Budget directory cleanup after the image-era removal (third pass)

Method: every file of `📦️budget` run with `SEMIO_LANGUAGE=en bun test --timeout 200000 ./<path>` **from the repository root** (a first sweep from the budget directory failed on cwd-relative roster reads; most of the "~35 red files" were that). Harness tests (`Original parent Script process invocation required`) go through `repo test-file`; it runs a sealed snapshot, so an edit reaches it only on the next run.

| Area | Verdict | Change |
| --- | --- | --- |
| `⚖️law/🌐️native` | declared and dropped | native ledger areas `rustc-ice` (16 MiB, `.cargo/config.toml`), `rustc-gate` (16 MiB), `first-open` (64 MiB), `cargo-closure` (`.cache/w`, 64 MiB) declared; native root cap 8960 MiB to 9120 MiB; machine `defaultTotalBytes` 262498418688 and the five changed weights, the guide (244.5 GiB) and README (8.9 GiB) numbers recomputed. The obsolete leaked-image scopes `compiler-lane` (`.cache/compiler/darwin`) and `compiler-lane-checkout` (`.cache/x`) are removed from `🥚️leaked-births` (schema, EN/DE description, test). A blocker-report vector no longer names `.cache/x`, a German text no longer spells `.cache/b-Partitionen`, and the worker-status fixture policy names `.cache/b/c`. The stray-cache-root test (`git ls-files --others --ignored` over 200k files) still times out at its hard-coded 120 s under load 70; it is a repository scan, not a ledger fact. |
| `retire-product-lane` leftovers | deleted | target `cache-retire-product-lane`, schema consts `ProductLaneRetirement`/`ProductLaneRetirementReason`, `🎯️lane` module and test, `retireRepositoryProductLaneIfQuiescentV1`, selection test `product-lane.*`, bootstrap fixture `image-recovery/product-lane.json` and the orphan `relayout.json`. No importer existed. |
| `nativeDirectoryRefreshAgeV1` | nothing to restore | it exists nowhere (no definition, no importer); the only hit is an error-text sample in the replica hydrate test. |
| reset `⚡️recovery` | deleted | `withInactivePublicationRecoveryV1` had no caller; `observeInactivePublicationV1` is gone from reset. Module, test and registry rows (literal deadlines, language allowlist, 7 bazel scope rows) removed. |
| reset `📋️profiles`, `⌛️wait` | rewritten / deleted | profile ports gained `pendingRetirementGeometryV1` and `repositoryCacheRetirementReservationsV1`. The Rust reclaim wait (`reclaimRepositoryRustImageWithWaitV1`, its helpers, schema `RustReclaimWait*`) had no caller: deleted with its test; `pressure.json` moved to `♻️reclaim/🧪️tests` and regenerated for the 1 GiB floor. `🧩️images` relayout (no caller) deleted except `🚚️move`, which the cargo lane pool imports. |
| `🏪️store/🎟️reservation` | rewritten / deleted | `recovered` journal projection needs `root` and relative child directories; regrow and Products re-quote through State transfer deleted (`🤝️state-transfer` had no caller); `🍎️.ts` keeps the State partition test. |
| `🏪️store/🧪️tests` | rewritten | phase test follows the `withRepositoryCacheStoreModeV1` delegation; queued roster declares the three new nonwaiting sites; required/store/reservation tests updated (see fork notes in the closing report). |
| `📥️opening/🧪️tests` | rewritten | layout and elastic-charge assertions follow the current opening text; lane-root oracle takes all shared prefixes of the schema. |
| `🧭️root` | rewritten | the "outside every checkout" directory is no longer the scratch tmpdir (which lives below the checkout). |
| `🧪️tests/reader.ts` | rewritten | reads the corpus for `linux`, like the Rust twin (the macOS-only compiler parent is not in the portable base). |
| private repository | code gap fixed | `🧪️testing/🧫️private-repository` lost its host-free pin (40 GiB) in the image removal, so budget and strict-storage sizing saw different live free bytes ("Rust cache envelope disagrees with repository total budget"). The pin is back (`pinHostFreeBytesForSizingV1`). |
| publication group | rewritten / deleted | setup, roles (install text under 256 characters), native-build, owner, prepared-worker updated or pruned; directory envelope layout gained the `usage` file (`📁️directory/⚓️envelope`). |
| graph headroom | rewritten / deleted | see "Still red". |
| `📥️parent` suite | rewritten / deleted | 44 pass under `repo test-file` after removing the image publication, factory and inactive-metadata tests. |

### Still red
- Closures suite (`🕸️graph/📏️headroom/🧾️closures/🧪️tests/🟦️.ts`, 23 scenarios), session test, `🔢️batch`/`🛟️unknown-leaf` teardown, `⚓️anchor` after the first cut vector: the darwin `mounted-image` backend is still the default (`preferred: kernel-quota`) and the private-repository teardown legitimately runs `hdiutil`; "too many disk images attached" starves it, and leftover `.cache/b/o-<sha>` children break `readNativeStorageMountedChildV1`. These belong to the image-removal change that is still in flight (backend selection), not to the budget tests.
- Anchor: the directory envelope descriptor now re-admits children while the `prepared` hook runs (`🔨️modules/📁️filesystem/🧾️observation/📁️descriptor`, posix only); the Windows hook is not patched and the deliberately thrown cut marker closes the Original admission for the following vectors.

### Final sweep (plain bun from the repo root, 144 files, load 20 to 70)
135 green. Not green under plain bun: `🧪️tests/📥️parent` (harness only, 44 pass via `repo test-file`), `📡️session/📏️bootstrap` and `🚦️startup` (harness only, pass via `repo test-file`), `📥️required` (green alone, one flaky `JSON Parse error: Unexpected EOF` of its child while another sweep runs), and the open items above: closures `🟦️.ts`, `♻️groups` (400 s timeout), `📡️session/🟦️.ts` (child `ResourceLoanDeadlineExhausted` under load), `🔢️batch` teardown, `⚓️anchor`. `🛟️unknown-leaf` was not in the plain-bun set (harness only).
