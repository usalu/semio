# 🧩️ eight-reds: patches and findings (2026-12-23)

`sh apply.sh` checks, `sh apply.sh --apply` writes; name groups to take only some: `red-tests` `seal-scanner` `preflight-exports` `dead-imports`.
Not run: the type check (no "install done" received), cargo (the Rust change in `seal-scanner` was compiled with plain `rustc` as single functions only).

## Red files
| file | result in the copy | cause |
|---|---|---|
| install-door | 7/0 | outdated: the reinstall opt-out guard (`🔒️reinstall-optout`) refuses a `repo` started without it |
| checkout-test | 49/0 | the same |
| 🕸️resolution | 4/0 | outdated: content store (manifest text instead of JSON with bytes, contents published) and the native test birth |
| 🟢️node | 4/0 | outdated: content store, loader runs from a file; defect: a plain `bun test` scratch below `.cache` was taken as configured by the birth. Verified with the sandbox path limit raised from 56 in the copy; the live root needs exactly 56 |
| mcp-build-birth, hub, 🚪️command | 2/0, 5/0, 2/0 | unchanged; red only in an incomplete copy (my earlier baseline was wrong) |
| 🌱️birth/🧪️tests/🟦️.ts | 18/4 (was 0/1) | fixed: missing generated files (copy) and Ajv `strictRequired` against conditional `required`. Open: two expect a `generate-stdio-format-claims` launch for Shooting; native root retry times out after 66 s; the cold playground reading of the router finds no serve branch |

## Preflight
Live tree, read-only, load 9: 34.4 s before; 18.8 s cold and 12.8 s warm after. One walk over all sealed entries (`listNxAuthorizerSourcesV1`, per entry only after a refusal), Cargo and the crate boundaries beside it. 5305 files both times, 0 refusals, 1 type-only warning (`IncrementalControlV1` in `🩹️pointer-repair`).
Tests 7/0, `🚪️entry-closure` 3/0; the authorizers' `🟦️.ts` cannot run in the copy (path too deep).

## Dead imports
The export check refuses only inside sealed closures, where the live tree has no gap: these gaps do not block a seal today.
False alarms of the script: `appendServeEventV1`, `ServeEventV1`, `serveClassifyLineV1`, `foldServeEventsV1`, `NativeDisposableImageV1` (re-exported), and the five escaped paths.
- Removed on purpose (commits 95907161be5, a4148354808, d9a463a0f42; later edits kept the removal): in `dead-imports`: generated-routing (pruned), lane fit, CAS host bound, bound generation, retirement mode, image grow recovery.
  Not patched, because their other tests fail too: `🗄️cas/🧪️tests/🏝️allocated`, `🧊️owned-volume`, `🧩️shard/🧪️tests/📏️volume`.
- Never exported in any commit, nor found in the tickets or `~/.l`, so neither removed nor recoverable from here (tests kept):
  - 🏃️process/📦️artifacts/🏗️native-build/📈️telemetry/🧪️tests/timeline-budget.test.ts | tests 1 | createTimelineAppenderV1:never
  - 📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧪️tests/🔐️workspace-lock/🟦️.ts | tests 1 | preparedWorkspaceLockInputsV1:never
  - 🤝️shared-worktree/🔁️replica/🕳️blind-journal/🧪️tests/🟦️.test.ts | tests 1 | contentRunsV1:never
  - 🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/📈️grow/🧪️tests/🪆️nested/🟦️.test.ts | tests 1 | detachNestedNativeImagesV1:never nativeImageNestedDevicesV1:never
  - 🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🪦️funded-retirement/continuation.test.ts | tests 1 | classifyPersistentFundedRetirementContinuationV1:never
  - 🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🪦️funded-retirement/🟦️.test.ts | tests 6 | classifyPersistentFundedRetirementContinuationV1:never
  - 🏃️process/📦️artifacts/🏗️native-build/📥️inputs/🤲️continuations/🧪️tests/🔚️retirement/retirement.test.ts | tests 2 | retireInputOwnersV1:never
  - 🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧪️tests/🔎️startup.test.ts | tests 1 | withNativeBuildStartupPhaseV1:never
  - 🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🩺️failure-diagnosis/🧪️tests/aggregate-evidence.test.ts | tests 1 | nativeBuildFailureEvidenceV1:never
  - 🏃️process/📦️artifacts/🕸️wasm-build/🧪️tests/tempfail-retry.test.ts | tests 2 | retryWasmCargoOnTempfailV1:never
  - 🏃️process/📦️artifacts/🕸️wasm-build/🧪️tests/🩺️failure/🟦️.ts | tests 3 | reportWasmFailureV1:never
  - 🏃️process/🔒️leases/⚖️fairness/🧪️tests/🚦️blocker/🟦️.ts | tests 1 | queueBlockingIndexV1:never
  - 📚️library/⚡️caching/📦️artifacts/💾️storage/🧪️tests/lease-admission.test.ts | tests 0 | withRepositoryCompilerLeaseScopeV1:never
  - 📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🆘️host-free/🧪️tests/🟦️.ts | tests 5 | laneImageHostKeepBytesV1:never laneHostFreeDeficitBytesV1:never
  - 📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/📍️placement/🧪️tests/birth-reclaim.test.ts | tests 1 | laneBirthRequirementV1:never
  - 📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/💾️disk-admission/🟦️.ts | tests 3 | laneDemandBytesV1:never planPoolDiskAdmissionV1:never poolLaneFootprintBytesV1:never poolLaneReservedBytesV1:never
  - 📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🧪️tests/owns-image.test.ts | tests 2 | laneOwnsImageV1:never
  - 📚️library/🎛️commands/🛠️dev/🎮️playground/🤝️successor/🔗️joined/🟦️.ts | tests 0 | OWNED_JOINED_SERVE_NONCE_ENV_V1:never readOwnedJoinedServeReceiptV1:never
  - 📚️library/🎛️commands/🛠️dev/🎮️playground/🤝️successor/🔗️joined/🧪️tests/🔬️.test.ts | tests 2 | ownedJoinedServeReceiptPluginV1:never OWNED_JOINED_SERVE_NONCE_ENV_V1:never
  - 📚️library/🎛️commands/🛠️dev/🎮️playground/🧱️stages/🧪️tests/🟦️.ts | tests 1 | generatedStageV1:never readGeneratedStageResultV1:never
  - 📚️library/🎛️commands/🛠️dev/📸️cut/🧪️tests/🔤️closure.test.ts | tests 2 | playgroundRetainedEntriesMatchV1:never
  - 📚️library/🏗️build/🌡️host-capacity/💽️disk/🧪️tests/🛟️sparse-discount/🟦️.ts | tests 3 | discountSparseGrowthV1:never
  - 📚️library/🏗️build/🌡️host-capacity/🧪️tests/🏁️lingering-run/🟦️.ts | tests 4 | processExistsV1:never processZombieV1:never
  - 📚️library/🏗️build/🏡️resident/🧪️tests/🌐️host/direct-pin.test.ts | tests 1 | directSnapshotPinEnvironmentV1:never
  - 📚️library/🏗️build/🏡️resident/🧪️tests/🏷️stall-phase/🟦️.ts | tests 2 | bootPhaseLabelV1:never
  - 📚️library/🏗️build/🏡️resident/🧪️tests/👻️requester-gone/🟦️.ts | tests 2 | withoutHostRequesterV1:never
  - 📚️library/🏗️build/🏡️resident/🧪️tests/🔏️host-seal/🟦️.ts | tests 5 | HOST_SEAL_ENVIRONMENT_V1:never hostSealOfEnvironmentV1:never
  - 📚️library/🏗️build/🏡️resident/🧪️tests/🔏️host-seal/🧪️vectors.test.ts | tests 2 | hostSealOfEnvironmentV1:never
  - 📚️library/🏗️build/🕸️graph/🧮️derived-nodes/🧩️closure-kinds/🏭️walk-farm/🧪️tests/🟦️.ts | tests 11 | ownerWalkFarmBindingV1:never
  - 📚️library/🏗️build/🧭️invocation/🗓️schedule/🧪️tests/mcp-lock-diagnostic.test.ts | tests 1 | scheduledTaskFailureLinesV1:never
  - 📚️library/🏗️build/🧺️fleet-collect/🧪️tests/🔄️stale-daemon.test.ts | tests 1 | staleDaemonDecisionV1:never
  - 🤝️shared-worktree/🖼️fixed-images/🧪️tests/🟦️.ts | tests 14 | attachCasVolumeV1:never
  `🔗️joined` is product code among them: it cannot load.

## Seal gap (b): package imports run unsealed code (proposal, not built)
The seal writes into `files/`: every workspace manifest, the closure through bare `@semio-tech/*` specifiers, and `files/node_modules/@semio-tech/<name>` directory links (junction on Windows) into the sealed packages. Third-party packages stay in the worktree's `node_modules`; the seal records the `bun.lock` digest and refuses another one.
Measured: walk today 1.37 s, 4755 files, 46.6 MB, copy 2.40 s; following the packages +0.35 s, +5 files, under 0.1 MB, 9 own packages, nothing unresolved.

## ✋️holds
1. `✋️holds` (only in the replica journal) sets `SEMIO_REPO_SELF_REINSTALL=off` for children and stage commands on a machine with held stages.
2. It belongs to "held stages": `fleet-host`, `worker-status`, `native` never start until the macOS grant is settled.
3. Live has no `held` in the ready schema and reports the typed fault `consent-blocked` instead.
4. So the brake has nothing to protect, and the list would put one machine's need into the shared schema.
5. Recommendation: drop `incoming-brake`; if a hold is wanted, bring hold and brake as one per-machine feature.
