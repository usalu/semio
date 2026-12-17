# Image stack removal — TS fork C (library importers)

No cargo, no test runs, no typecheck (bun not on PATH of the fork); all edits by inspection. Only JSON/`node --check`/`sh -n` validity checked.

## Done (under `🧰️framework/🛍️products/🦑️repo/🔨️modules/`)

- `📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool`: acquisition is plain directory lanes; shard/commitment/drain/grow/relocation/recovery-transition removed. `recoverStorage` now evicts idle lanes until `availableBytes(id) >= minimum` (host floor from `📦️budget/🛡️floor` `sampleRepositoryHostFloorV1`). `🧩️image`, `📍️placement`, `🏠️home-lanes` and tests `birth-wait`, `admission`, `fit`, recovery fixtures deleted. `imageFaultV1`/`removeInImageV1` and mount handling in lane removal gone. `🎯️product` no longer births images. Schema messages `laneFullGrows|laneFullCapped|poolBirthWaiting|poolBirthFailed` removed.
- `🧱️component`: used bytes from `statfs` of the cache root; no `image`/commitment passed to the lease.
- `🧹️gc`: `measureUnitImagesV1`, `worstImageNeedBytesV1`, `gcCapacityBytesV1`, shard measures removed; `hostReliefNeedBytesV1(free,total)` = floor − free (`repositoryHostFloorBytesV1`); `🏦️headroom` lost image-mount/effective/honest/writable; `♻️auto-reclaim` lost `rustImageOfV1` and the `--image/--mount` args; `🦀️native` lost `images`; `🧵️lanes` no longer retires images; `🖼️image-need` test dir deleted; host-relief corpus rewritten for the floor rule.
- `🚪️launch`: `retryAfterOutOfSpaceV1` now `withEnospcReliefV1` (typed refusal and `sleep` option gone); `reportLaneFullV1` deleted; `📜️script.ts` leaked-image reclaim call removed. `🏃️process/🕸️wasm/🔣️policy` no longer uses `NativeImageFullErrorV1`/lane-grow retry.
- `🏗️build`: sidecar ready (`image-small`, shard loop, heal spawn), `🧷️products-image` deleted, texts key removed, signed-fleet/sidecar tests without hdiutil; `📏️incremental` runner lost detach-mounts (+ tests, fixture); sealed trampoline no longer attaches fixed images.
- `🤝️shared-worktree`: `🖼️fixed-images` deleted; boot shim (`🐚️.sh`) lost `attach_images`/`opener_run`/`bound_alive`; entry `🟨️.mjs` lost background attach; mesh sidecar lost `🛡️detach`, build-images tier, image ports/retire, texts/schema keys/tests; replica lost the StorageKit watch; attest lost `storagekit-wedged` (TS, schema, Rust `⚖️fleet`, test, text).

## Not done / handoff

1. `🏗️build/🌡️host-capacity/🧹️disk-recovery`: registry still declares `relief:"image"`, class `image`, rows `leaked-images`, `image-slack`, `nx-native-data` (collector `native-shards`), collectors `image-sweep|image-reset|native-shards`, `🖼️image-slack`, `🧱️native-shards`, `🔌️real` image recovery (`runImageRegrowV1`, `runImageReclaimV1`), tests `image-launch-pressure.json`, `🚀️image-launch.test.ts`. Needs schema+TS+tests+texts in one change (all rows become `host`).
2. `🧹️disk-watermark/🔌️real` shard facts and `floor.sparseImages` (+ `snapshotBackingKindV1` `hosted`), `🧺️fleet-collect/{🧹️leaked-images,🖼️cache-images,🔌️real}`, `🧹️cache-gc/{⌨️command,🏃️runner,🧟️orphan-state-roots,🧟️orphan-images}`, `🧪️testing/{🔬️slice-lab,🧫️private-repository}`, `📥️inputs/💾️storage/🟨️.mjs` (elastic headroom protocol), `🏃️process/…/🏗️host-capacity` (`🎫️gate`, `📡️sampling`, `💽️disk`, `💿️disk-probe`), `⚖️laws/👓️image-lease-readers`.
3. Cross-cluster: `withNativeRecheckWindowV1` still lives in `💾️storage/🍎️image/📡️roster` and is imported by `🧰️native-helpers`, `🏡️resident/…/🪟️recheck`, `🧾️receipt/…/📥️snapshot` and tests: cluster A must move it (and `createNativePhysicalGateV1`) out of 🍎️image before the delete.
4. `🏗️compiler/🛤️lane` (cluster B) still spreads `commitmentBytes` into `acquirePooledLaneV1`/`acquireProductLaneV1` requests; the pool no longer reads it (harmless spread, drop it).
5. `🚉️land/🧊️image` is NOT a disk image (module capture of the land tool): keep it; the parent's list entry is a false positive.
6. Left on purpose: `own`/`allowOwn` in `laneReliefOrderV1` (shared with the Rust twin fixtures `watch.json`, `host-relief.json`), `laneRecoveryClaimNameV1`, `volumeMetadata` in the lane schema; docstring wording "image" in several modules.
7. Nothing was typechecked or tested: the parent must run the serial typecheck/tests for the touched directories.

## Disk-watermark cluster (`🏗️build/🌡️host-capacity/🧹️disk-watermark`, `💽️disk`, remote-cache sizing)

Watermarks now judge the host volume (cas and workspace, plain directory partitions included) only. No test, typecheck or cargo build ran.

Deleted:
- Policy `images`, `floor` (lookahead, sparseImages, compactBeforeEvict), `admission.hostEmergencyBytes`; override `images`; state `images`, `floor`, `gc/last.scope|image`, `stuck.help`.
- Code: `measureDiskImageFactsV1`, `measureSparseImageFactsV1`, `markDiskHostBoundV1`, `diskHostBoundV1`, `hostBound`, the shard-ledger use, `decideDiskImagesV1`, `resolveDiskImageMarksV1`, `diskImageReclaimV1`, `diskFloorLookaheadBytesV1`, `diskVolumeScaledBytesV1`, `diskHostGrowthBytesV1`, `diskHostRequiredBytesV1`, `diskCompactFutileUntilV1`, scopes `image|compact|grow`, the `idleCollectorAlive` port, the `🧾️compact` module.
- A heavy admission now needs `hardBytes + need` on the host volume.
- Messages: `startedFloor`, `startedImage`, `startedCompact`, `startedGrow`, `statusImage`, `scope.*`, `stuck.help.build-images` (`backedOff` and `deferred` reworded, en+de).
- Tests: host-bound, image-areas, floor (with oracle and fixtures), compact-backoff, failed-compact, host-growth (fixture and oracle), image cases of the main suite; scenarios 24-35 of the corpus, `bound` of the backoff fixtures.

Rewritten: controller (host only), python oracle, corpus and its schema, `💽️disk` admission, `remote-cache/📏️sizing` (host floor from `repositoryHostFloorBytesV1`), status Rust twin (`💽️disk/🦀️.rs`, `report.json` without `images`), admission Rust twin (`💽️disk/kernel.rs`, `physical.rs`, tests, `admission.json`: no `rust_image`, no shard ledger, no `mounted-image` backend).

Risks:
- `repo` Rust binary must be rebuilt: the admission twin compiles the policy and schema in.
- `🍎️image/🧩️shard/🧪️tests/📏️volume` still imports `diskVolumeScaledBytesV1` and `floor.engageBelow`: delete it with `🍎️image`.
- `🏗️host-capacity/🧪️tests/🔁️current-decision` shows `./helper.ts` unresolved (not mine).
- The `hostBound` of unit-cache growth reservations is another concept and stayed.
- Fixtures were re-serialised with indent 1 or 2: expect whitespace diffs.

## Ready image guard removal

- Deleted sidecar `🚦️ready/🖼️image-guard` (module, schema, tests, `🧪️tests/🖼️image-guard`) and its schema-index entry; `readyNoSpaceEvidenceV1` was image-only and went with it.
- `🚦️ready/🟦️.ts`: removed the image facts/verdict/relief/collect wiring, the `image-full` and `image-short` codes, refusals and texts (en+de), the `low` and `collectImage` ports, the `partition`/`total`/`host`/`limitedByHost` fields of `ReadyDiskShortV1`; `recover` is the plain-disk path only.
- `🧺️fleet-collect/🔌️real`: the store is the plain partition directory. Refresh oracle no longer lists `image-full`.
