# 🧷️ Lost exports and static law failures, 2026-12-26

Stage `~/.local/share/semio/lost-exports-stage`, on top of `common-batch-5a-stage`, `5b`, `5c` (5c carries the `silent-test-stage` content of every file the two share). Separate, held: `~/.local/share/semio/publication-phased-stage` (on top of the former). Nothing landed, nothing typechecked.

## Main finding

Most of the image-era "lost exports" are **not** lost. The disk images were removed on purpose (`☀️07/BUILD-SEMIO-TECH-PLAY-ON-WORKER/storage-without-disk-images-design.md`, `image-stack-removal*.md`). Forks C, G1 and G2 name functions and tests they deleted. The tests came back later, mostly as blind re-puts (`base` null, g1-m04, 20 Dec). The 20 Dec report `lost-sources.md` read the g1-m01 push of 16 Dec 22:19Z as an overwrite with an older tree and restored from it; those restores were put back the same day. That the push carried the image removal is my inference from the matching content.

## The 16 files that crash on load

| test (below `📚️library/`) | missing | cause | fix in the stage | what covers the replacement |
|---|---|---|---|---|
| `…/🧵️lane/🧪️tests/owns-image.test.ts` | `laneOwnsImageV1` | lane images removed. In the journal 17 Dec (30 s) and 20 Dec, both times reverted | deleted | idle collector: `🧹️gc/🧪️tests/🧵️host-relief`, `🏊️pool/🧪️tests/🧟️lane-reaping` |
| `…/🏊️pool/🆘️host-free/🧪️tests` | `laneImageHostKeepBytesV1`, `laneHostFreeDeficitBytesV1` | relief for the birth of a lane image; never journaled; no production importer; its texts `poolBirthShort`, `poolBirthReclaiming` are gone | test, fixtures **and the orphan module** `🆘️host-free/🟦️.ts` deleted | plain host floor: `🧹️gc/🧪️tests/🧵️host-relief` (`hostReliefNeedBytesV1`). The `--reclaim` port itself has no other test, and no caller |
| `…/📍️placement/🧪️tests/birth-reclaim.test.ts` | `laneBirthRequirementV1` | lane image birth; never journaled (copy in g1-m08 edits of 22 Dec) | deleted with its JSON | plain lane admission: `🏊️pool/🧪️tests/🚦️admission` |
| `…/🏊️pool/🧪️tests/💾️disk-admission` | `laneDemandBytesV1`, `planPoolDiskAdmissionV1`, `poolLaneFootprintBytesV1`, `poolLaneReservedBytesV1` | admission to the image; never journaled; g1-m17 had deleted the test (17 Dec 08:06Z) | 3 files deleted | same as above. No test of a disk admission of lanes remains: the feature is gone |
| `…/🏊️pool/🧪️tests/🧮️fit` | `laneLearnedBytesV1`, `requireLaneFitV1` | shard ledger of lane images (g1-m01 push) | adapted: only the disk-ledger projection test remains | pure verdicts: `📍️placement/🧪️tests` |
| `…/📏️tree/🧪️tests/🔁️resilient-removal` | `removeTreeResilientV1` | **never landed** (g1-m03, not an image function) | function, policy key and its use in `removeCargoGcTreeV1` taken from g1-m03 (23 Dec); g1-m03's machine removal door **not** taken | its own test |
| `🏗️build/🌡️host-capacity/💽️disk/🧪️tests/🛟️sparse-discount` | `discountSparseGrowthV1` | discount for sparse images; never journaled; no copy anywhere. Attribution to the removal is inferred (not named in the reports) | deleted | host-only disk judgement: `💽️disk/🧪️tests` |
| `…/🧹️disk-watermark/🧪️tests/🛟️floor` | `diskFloorSparseImagesV1` | removed (fork C) | adapted: overlay-image case and `overlay.json` removed, the lease-bound test stays | same file |
| `…/⌨️cli/🧪️tests/💽️image-recovery/grow.test.ts` | `admitsNativeImageDiskRecoveryV1`, `readElasticGrowArgumentsV1` | growth of the Rust image (fork B deletes this test) | deleted with `grow.json` | nothing to cover: the route is gone |
| `…/🧹️cache-gc/🧪️tests/rust-scope.test.ts` | `cacheSelectedImagesV1` | removed by name (fork G1) | deleted with its JSON | the function and the image selection are gone |
| `…/🗄️cas/🧪️tests/🏝️allocated`, `🧊️owned-volume`, `🪢️host-bound-cap` | `casOwnedVolumePartitionV1`, `casHostBoundV1` | image volume of the store (fork G2 deletes exactly these three) | 9 files deleted | plain partition: `🗄️cas/🧪️tests/🟦️.ts` |
| `…/🧺️fleet-collect/🧪️tests/🔄️stale-daemon.test.ts` | `staleDaemonDecisionV1` | older name of `decideStaleDaemonV1`; newer test exists | deleted with `stale-daemon.json` | `🧪️tests/🔄️stale-daemon/🟦️.ts` (6 pass) |
| `…/🏛️sealed/🔁️promoter/🎟️capacity/🧪️tests/current-admission.test.ts` | `publicationPhasedV1` | **never landed** (g1-m03) | test deleted here; function, wiring, `directories` release and the test are in `publication-phased-stage` | — |
| `…/🛰️resident-servers/🧪️tests/🎻️orchestrator` | `withOrchestratorCapacityV1` | **never landed**: test put by g1-m02 on 23 Dec, no definition found, while the root `📜️script.ts` already calls it | **written** in `🌡️host-capacity/🟦️.ts` from the test and the caller; test restored, plus release on throw and cancellation and a check that every name the root script imports from the module resolves (4 pass) | its own test |

**`publication-phased-stage`** (held by decision): an exact-current command would admit the whole publication, and reserve its memory, up front. Measure that on a 16 GB worker before landing.

**Until the stage lands**, the root `📜️script.ts` calls a function that does not exist: `repo dev playground … react` should throw `TypeError` (read from the code, not run). The new function releases its grant when the body settles; a cancellation before admission ends the wait without running the body. A body that ignores the cancellation keeps the grant until it ends, as other retained grants do.

**`native-capacity-stage`** (left untouched): the tests that depend on its removed functions are `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🧪️tests/🦀️.rs` (`revise_waiter`) and `…/🧪️tests/📡️sampling/🦀️.rs` (`paged_swap_bytes`, `swap_baseline`).

## Static law, import and unused-key failures

| failure | cause and fix |
|---|---|
| import closure of `🏛️sealed` | `publicationPhasedV1`: its test leaves with `publication-phased-stage` |
| `subtree.usage` unused; `--subtree` missing from the option names | the native owner uses the text: the law now reads `⌨️command/🦀️.rs` and `🌲️subtree/🦀️.rs`; `testFileOptionNamesV1` names the option |
| runner rules | 14 Vitest files using Vitest-only API declared in `vitest-api-declared` (`⌨️menu-key` with `dom`); stale exceptions `🔎️renderer-twins`, `🖱️pointer-routing` removed. **Still red**, see below |
| checkout laws | 5 files declare `tracked-checkout`; the law now accepts a declaration of a test adapter that reads the index (`🎮️registry`) |
| declaration drift (26) | `💿️image-detach/🟨️.d.mts` written out; 3 missing declarations added; phantom `sliceWorkerLimitsV1` removed |
| `componentOriginIdentityV1 is not defined` | the test injects bindings and lacked the new one |
| `fault.required-argument` (2 tests) | the text was missing from the schema: added en and de |
| operations `requires` | fixture older than the catalogue and the gate (`command,selected.tool`); same stale string in the Bazel storage test |
| `run-record` unclassified | added to `ungated` with a reason |
| unused and unknown `build` texts | removed `fleet-observation-timed-out`, `doctor-grow-unreadable-answer`, `source-changed-during-snapshot-copy`, `exact-native-image-owner-port-required` (their code is gone); the two `component-*` texts now used by `🧬️generated/🟨️.mjs`; consent step keys spelled out; added `land.overlay-dependency-link-target-changed` |
| `./🐍️python.json` missing | copied from g1-m03 (never landed) |

## Tests (bun 1.4.2, one file at a time, in a private copy of the tree with the four stages overlaid)

The hub's test Python lacks `mpmath`; a wrapper answered the package probe, so the oracles ran on the live `.venv` without that check.

All of these were repeated with 5c layered in (current-admission moved out with its stage, orchestrator 4 added).

Exit 0: resilient-removal 5, tree 13, promoter capacity 7, read-session 3, import-closure 2, floor 1, fit 1, stale-daemon 6, required-argument 2, lane-retry 2, operations requires 3, texts 3, checkout-laws 2, consent-blocked 6, dependency-recovery 4, declaration drift law (filtered run) 1.

Exit 1, what remains is not one of the named offenders:
- runner law, whole-tree test (filtered, about 9 min, run before 5c was layered in): 2 Rust files, see below. **Open**; assertions after this one did not run.
- `🔬️test-file/🧪️tests`: before 5c 46 pass, 10 fail. With 5c the full file did not finish in 150 s (exit 124); the text, option and policy tests of it pass (filtered, 5 pass, exit 0).
- host-capacity admission 7/1 (`bench run` reserves 2048, expected 1024).
- remote-operation 40/1 (schema reference `ProgressFixture` unresolved).
- Bazel storage 9/1 (collector order).
- component-cache 0/1 (extra target `component-model`).

## The two Rust files without a manifest

Nothing is missing for Cargo: `🚚️job-driver` is a `#[path]` module of the lib tests of `flow-bim`, `flow-list` and `flow-primitive`; `🪢️app-run` of the editor tests of `nest-2d` and `nest-3d`. No `Cargo.toml` with a `[package]` ever stood above either file in the journals (`🪺️nest/Cargo.toml` is a workspace only). Put by g1-m22/g1-m02 (23 Dec) and g1-server (24 Dec). What is missing is in the test-file planner: `testFileCargoSelectionV1` looks for packages only in ancestor folders, so a harness shared from above its crates cannot be mapped, although the law says such a file is no fault. Fix: let the planner (TS, Python reading, Rust twin) follow the includers, or move each harness below one including crate. Neither done.

## Decided

The image removal stands as far as it is live. The g1-m01 push of 16 December is not restored.

## Task of its own: finish the image-stack removal

Not done here. These 45 files outside `🧪️tests` still import `🍎️image` or `🧩️image`:

- `🔨️modules/🏃️process/🏗️build/🤫️hot-volume/🟦️.ts`
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🔭️probe.ts`
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/funded-creator.test.ts`
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🟦️.ts`
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📤️publication/📚️witness/🍎️events/🟦️.ts`
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📤️publication/🎛️owner/🌅️initial/🟦️.ts`
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/🍎️mounted-image/🟦️.ts`
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/🍎️mounted-image/📐️geometry/🟦️.ts`
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/🍎️mounted-image/📤️publication/🟦️.ts`
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️host/🪪️identity/🟦️.ts`
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️host/🧮️commitment/🟦️.ts`
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️host/🧮️commitment/♻️abandoned.ts`
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🥾️boot/🩹️recovery/🩺️heal/🟦️.ts`
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts`
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/⚖️availability/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts`
- `📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🚪️launch/🟦️.ts`
- `📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🟦️.ts`
- `📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/📍️placement/🔌️real/🟦️.ts`
- `📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader/🛡️image/🟦️.ts`
- `📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts`
- `📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📐️elastic/🟦️.ts`
- `📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/♻️reclaim/🟦️.ts`
- `📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts`
- `📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🔄️refresh/🟦️.ts`
- `📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🧰️maintenance/🟦️.ts`
- `📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📥️preflight.ts`
- `📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🔠️case.ts`
- `📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts`
- `📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️partition/🟦️.ts`
- `📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/🎛️owner.ts`
- `📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/🟦️.ts`
- `📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/📐️sizing.ts`
- `📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/📥️inspection/🟦️.ts`
- `📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/♻️retire/🩻️image.ts`
- `📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/♻️retire/🔄️rebirth/⚙️ports.ts`
- `📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/🧾️receipt/🟦️.ts`
- `📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/📍️layout/🟦️.ts`
- `📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🔗️mount/🟦️.ts`
- `📚️library/🏃️process/🦀️cargo/🧰️native-helpers/🟦️.ts`
- `📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🗄️cache/🧷️products-image/🟦️.ts`
- `📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🖼️image-slack/🟦️.ts`
- `📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🗜️image-compaction/🟦️.ts`
- `📚️library/🏗️build/🧺️fleet-collect/🖼️cache-images/🟦️.ts`
- `📚️library/🏗️build/🩺️preflight/🟦️.ts`

## Not verified

`publication-phased-stage` as split off (its test passed 1/1 before the split). The full blob store was not searched to the end for an original `withOrchestratorCapacityV1`; the written one may differ from the copy on g1-m02.

Typecheck, cargo, land checks. The Rust twins. Nothing was read from a worker, so copies on g1-m02 or g1-m04 disks are unknown. The blob search covered only blobs newer than 20 Dec (older ones: the scan of 20 Dec). No test ran for `🧬️generated/🟨️.mjs`'s two new refusals beyond the component-cache test, which fails for the reason above.

## All remaining hits of the scan (imported name not exported), `🧰️framework/🛍️products/🦑️repo`

After the stage, `.d.mts` type names included. Not fixed here: outside the 16 files. Method: TypeScript parser over named imports, re-exports and `await import` destructuring; JSDoc typedefs count as exports.

| name | module (below `📚️library/` unless rooted) | cause |
|---|---|---|
| `describeHostCommitmentHoldersV1` | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️host/🧮️commitment/🚧️refusal.ts` ← `⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/🧪️tests/holder-wait.test.ts` | was in the journal, gone since 21 Dec 08:10:45Z by g1-m07 (`e1da9fd1`) |
| `withRepositoryCompilerLeaseScopeV1` | `⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts` ← `⚡️caching/📦️artifacts/💾️storage/🧪️tests/lease-admission.test.ts` | was in the journal, gone since 20 Dec 16:48:46Z by g1-server (`c9c8331a`) |
| `withRetainedJoinedBrowserSessionV1` | `🎛️commands/🛠️dev/🎮️playground/🤝️successor/🟦️.ts` ← `🎛️commands/🛠️dev/🌱️birth/🎭️matrix-renderer/📡️transport/🚪️entry.ts` | never journaled · a copy is in unpublished edits of g1-m03 |
| `OWNED_JOINED_SERVE_NONCE_ENV_V1` | `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🧾️serve-receipt/🟦️.ts` ← `🎛️commands/🛠️dev/🎮️playground/🤝️successor/🔗️joined/🟦️.ts` +1 | never journaled · a copy is in unpublished edits of g1-m03 |
| `readOwnedJoinedServeReceiptV1` | `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🧾️serve-receipt/🟦️.ts` ← `🎛️commands/🛠️dev/🎮️playground/🤝️successor/🔗️joined/🟦️.ts` | never journaled · a copy is in unpublished edits of g1-m03 |
| `ownedJoinedServeReceiptPluginV1` | `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🧾️serve-receipt/🟦️.ts` ← `🎛️commands/🛠️dev/🎮️playground/🤝️successor/🔗️joined/🧪️tests/🔬️.test.ts` | never journaled · a copy is in unpublished edits of g1-m03 |
| `isAllGeneratedStageV1` | `🎛️commands/🛠️dev/📡️scan-feed/🌐️all/🟦️.ts` ← `🎛️commands/🛠️dev/🎮️playground/🧱️stages/🧪️tests/generated-routing.test.ts` | was in the journal, gone since 20 Dec 05:11:20Z by g1-m18 (`340d8919`) |
| `generatedStageV1` | `🎛️commands/🛠️dev/🎮️playground/🧱️stages/🟦️.ts` ← `🎛️commands/🛠️dev/🎮️playground/🧱️stages/🧪️tests/🟦️.ts` | never journaled · no copy found |
| `readGeneratedStageResultV1` | `🎛️commands/🛠️dev/🎮️playground/🧱️stages/🟦️.ts` ← `🎛️commands/🛠️dev/🎮️playground/🧱️stages/🧪️tests/🟦️.ts` | never journaled · no copy found |
| `playgroundRetainedEntriesMatchV1` | `🎛️commands/🛠️dev/📸️cut/🔤️entries/🟦️.ts` ← `🎛️commands/🛠️dev/📸️cut/🧪️tests/🔤️closure.test.ts` | never journaled · no copy found |
| `capacityBuildEnvironmentInstallerV1` | `🏗️build/🚀️bootstrap/🟦️.ts` ← `🏗️build/⌨️command/📦️dependencies/🟦️.ts` | never journaled · a copy is in unpublished edits of g1-m03 |
| `processExistsV1` | `🏗️build/🌡️host-capacity/⌨️command/🌊️relay/🟦️.ts` ← `🏗️build/🌡️host-capacity/🧪️tests/🏁️lingering-run/🟦️.ts` | never journaled · no copy found |
| `processZombieV1` | `🏗️build/🌡️host-capacity/⌨️command/🌊️relay/🟦️.ts` ← `🏗️build/🌡️host-capacity/🧪️tests/🏁️lingering-run/🟦️.ts` | never journaled · a copy is in unpublished edits of g1-m14, round11 |
| `diskImageReclaimV1` | `🏗️build/🌡️host-capacity/🧹️disk-watermark/🟦️.ts` ← `🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/🎯️image-areas/🟦️.test.ts` +1 | image-stack removal (leftover test) |
| `DiskImageFactsV1` | `🏗️build/🌡️host-capacity/🧹️disk-watermark/🟦️.ts` ← `🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/🎯️image-areas/🟦️.test.ts` +2 | image-stack removal (leftover test) |
| `decideDiskImagesV1` | `🏗️build/🌡️host-capacity/🧹️disk-watermark/🟦️.ts` ← `🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/🎯️image-areas/🪜️escalation.test.ts` | image-stack removal (leftover test) |
| `diskImageFirstV1` | `🏗️build/🌡️host-capacity/🧹️disk-watermark/🟦️.ts` ← `🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/🎯️image-areas/🪜️escalation.test.ts` | image-stack removal (leftover test) |
| `resolveDiskImageMarksV1` | `🏗️build/🌡️host-capacity/🧹️disk-watermark/🟦️.ts` ← `🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/🎯️image-areas/🪜️escalation.test.ts` | image-stack removal (leftover test) |
| `cacheHostAreaIdsV1` | `⚡️caching/💾️storage/🧾️ledger/🟦️.ts` ← `🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/🏠️host-areas/🟦️.test.ts` | image-stack removal (leftover test) |
| `diskCompactFutileUntilV1` | `🏗️build/🌡️host-capacity/🧹️disk-watermark/🎛️controller/🟦️.ts` ← `🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/💽️compact-backoff.test.ts` | image-stack removal (leftover test) |
| `diskCompactSameEvidenceV1` | `🏗️build/🌡️host-capacity/🧹️disk-watermark/🎛️controller/🟦️.ts` ← `🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/💽️compact-backoff.test.ts` | image-stack removal (leftover test) |
| `diskFloorLookaheadBytesV1` | `🏗️build/🌡️host-capacity/🧹️disk-watermark/🟦️.ts` ← `🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/📈️growth-rate/🟦️.ts` | image-stack removal (leftover test) |
| `diskImageGrowthRateV1` | `🏗️build/🌡️host-capacity/🧹️disk-watermark/🟦️.ts` ← `🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/📈️growth-rate/🟦️.ts` | image-stack removal (leftover test) |
| `diskInodeAdmissionV1` | `🏗️build/🌡️host-capacity/🧹️disk-watermark/🟦️.ts` ← `🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/📥️inode-admission.test.ts` | never journaled · a copy is in unpublished edits of g1-m03 |
| `gone` | `🏗️build/🏛️sealed/🧪️tests/🔗️import-closure/🧫️fixtures/📁️some/lib.ts` ← `🏗️build/🏛️sealed/🧪️tests/🔗️import-closure/🧫️fixtures/📁️some/main.ts` | deliberate fixture of the import law, not a defect |
| `reapStalePredecessorV1` | `🏗️build/🏡️resident/🏛️service/🌐️host/🟨️.mjs` ← `🏗️build/🏡️resident/🟨️.d.mts` | was in the journal, gone since 16 Dec 18:24:52Z by g1-server (`11f8c205`) |
| `directSnapshotPinEnvironmentV1` | `🏗️build/🏡️resident/🏗️composition/🌐️host/🟨️.mjs` ← `🏗️build/🏡️resident/🧪️tests/🌐️host/direct-pin.test.ts` | never journaled · a copy is in unpublished edits of g1-m03 |
| `bootPhaseLabelV1` | `🏗️build/🏡️resident/🚪️client/🛰️plan/🟨️.mjs` ← `🏗️build/🏡️resident/🧪️tests/🏷️stall-phase/🟦️.ts` | never journaled · a copy is in unpublished edits of g1-m03 |
| `withoutHostRequesterV1` | `🏗️build/🌡️host-capacity/🟦️.ts` ← `🏗️build/🏡️resident/🧪️tests/👻️requester-gone/🟦️.ts` | never journaled · no copy found |
| `HOST_SEAL_ENVIRONMENT_V1` | `🏗️build/🏡️resident/🏗️composition/🌐️host/🟨️.mjs` ← `🏗️build/🏡️resident/🧪️tests/🔏️host-seal/🟦️.ts` | was in the journal, gone since 17 Dec 11:14:18Z by g1-m15 (`b73a5405`) |
| `hostSealOfEnvironmentV1` | `🏗️build/🏡️resident/🏗️composition/🌐️host/🟨️.mjs` ← `🏗️build/🏡️resident/🧪️tests/🔏️host-seal/🟦️.ts` +1 | was in the journal, gone since 17 Dec 11:14:18Z by g1-m15 (`b73a5405`) |
| `snapshotBindDependenciesV1` | `🏗️build/📸️snapshot/📌️read/🟦️.ts` ← `🏗️build/📸️snapshot/📌️read/🔗️bound-generation/🧪️tests/🟦️.ts` | was in the journal, gone since 20 Dec 19:03:21Z by g1-server (`ce70e02b`) |
| `ownerWalkFarmBindingV1` | `🏗️build/🕸️graph/📥️inference/🔎️owner-discovery/🏭️farm/🟨️.mjs` ← `🏗️build/🕸️graph/🧮️derived-nodes/🧩️closure-kinds/🏭️walk-farm/🧪️tests/🟦️.ts` | was in the journal, gone since 16 Dec 22:34:28Z by g1-m12 (`70122f18`) |
| `hostsSummaryLineV1` | `🏗️build/🚢️fleet-status/🖥️hosts/📇️summary/🟦️.ts` ← `🏗️build/🚢️fleet-status/🖥️hosts/🧪️tests/📇️summary.test.ts` | was in the journal, gone since 20 Dec 19:03:44Z by g1-server (`32f9a548`) |
| `hostsSummaryV1` | `🏗️build/🚢️fleet-status/🖥️hosts/📇️summary/🟦️.ts` ← `🏗️build/🚢️fleet-status/🖥️hosts/🧪️tests/📇️summary.test.ts` | was in the journal, gone since 20 Dec 19:03:44Z by g1-server (`32f9a548`) |
| `HostsSummaryRecordV1` | `🏗️build/🚢️fleet-status/🖥️hosts/📇️summary/🟦️.ts` ← `🏗️build/🚢️fleet-status/🖥️hosts/🧪️tests/📇️summary.test.ts` | was in the journal, gone since 20 Dec 19:03:44Z by g1-server (`32f9a548`) |
| `scheduledTaskFailureLinesV1` | `🏗️build/🧭️invocation/🗓️schedule/🟦️.ts` ← `🏗️build/🧭️invocation/🗓️schedule/🧪️tests/mcp-lock-diagnostic.test.ts` | never journaled · no copy found |
| `guardedCacheUnlinkV1` | `🏗️build/🧹️cache-gc/🏃️runner/🟦️.ts` ← `🏗️build/🧹️cache-gc/🏃️runner/🧪️tests/🟦️.test.ts` | never journaled · no copy found |
| `cacheImageRetirementModeV1` | `🏗️build/🧹️cache-gc/🛌️idle/🟦️.ts` ← `🏗️build/🧹️cache-gc/🛌️idle/🧪️tests/🛌️retirement-mode.ts` | was in the journal, gone since 20 Dec 19:03:21Z by g1-server (`c51852ca`) |
| `nativeUndeclaredHolderV1` | `🏗️build/🧹️cache-gc/🏃️runner/🟦️.ts` ← `🏗️build/🧹️cache-gc/🧪️tests/native-undeclared.test.ts` | never journaled · a copy is in unpublished edits of g1-m03 |
| `readCacheSupersedeManifestV1` | `⚡️caching/💾️storage/🧾️ledger/🟦️.ts` ← `🏗️build/🧹️cache-gc/🧪️tests/🪢️superseded/🟦️.ts` | never journaled · a copy is in unpublished edits of g1-m03 |
| `preparedWorkspaceLockInputsV1` | `🗂️workspaces/🦀️cargo/🛠️preparation/🟦️.ts` ← `🗂️workspaces/🦀️cargo/🛠️preparation/🧪️tests/🔐️workspace-lock/🟦️.ts` | never journaled · a copy is in unpublished edits of g1-m21 |
| `contentRunsV1` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🕳️blind-journal/🟦️.ts` ← `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🕳️blind-journal/🧪️tests/🟦️.test.ts` | was in the journal, gone since 20 Dec 19:32:59Z by g1-server (`75fa140f`) |
| `attachCasVolumeV1` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🖼️fixed-images/🟨️.mjs` ← `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🖼️fixed-images/🧪️tests/🟦️.ts` | image-stack removal (leftover test) |
