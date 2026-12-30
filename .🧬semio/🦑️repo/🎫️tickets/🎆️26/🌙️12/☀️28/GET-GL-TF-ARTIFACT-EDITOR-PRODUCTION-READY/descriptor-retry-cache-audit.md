# Descriptor retry and compiler cache audit

Read-only inspection, 2026-12-29; no build was launched. `🗑️generated/release-browser-descriptors-dec29-replay-restored.log:163–165` identifies the failed immutable cut `/Users/ueli/.l/3f08/c/2577242dab8f`, digest `2577242dab8f1264064e14f7ef50d5849de6615dada1fb5fea8895d5e7ee9336`. The failure at lines 4618–4628 is in derived replay’s `🔏️replay-probe/🦀️.rs`, lines 79 and 248. That physical cut still contains both bad `semio_os_spr::ids::EDIT_MAXIMUM_BYTES` references. A source fix in the live workspace cannot make this immutable cut correct; do not retry it as the corrected release source.

After the fix lands, the supported local retry is the same command, without an old snapshot override:

```sh
SEMIO_LANGUAGE=en repo ./📜️script.ts dev browser-describe stdio-mesh stdio
```

The browser-describe parser maps the omitted `--snapshot-root` to `--snapshot-sources` (`🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-describe/🟦️.ts:13–15`), producing and holding a new cut of the fixed checkout. Preserve the same local repository, normal release mode, toolchain and unit-cache configuration; do not substitute a manual compiler target, copied artifacts, or old `--snapshot-root`. The snapshot capture and source admission still need to complete.

The failed run used compiler image `/Users/ueli/.l/3f08/x/p-16c1dec9/m/u`, lane `q36d3cb`, product key `36d3cb254ab0fd8d0915dd11793650a6396976521471ea135458c6ab071aff19`, and target `t-ce555540` (log lines 206–221). At inspection the lane still exists and its `release` tree has 974 `.rlib` and 974 `.rmeta` files; the run reported 636 units at line 4613. The lane retention code explicitly publishes provenance on either success or failure before release (`🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts`, retention function around lines 155–165). The compiler store configures a shared source-keyed unit cache by default (`⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts:98,139–149`; `🛤️lane/🟦️.ts:51–54`).

The product lane key includes the held source-cut digest (`🏗️compiler/🟦️.ts:177–189`), so the new cut does not prove reuse of this exact product lane. Eligible unchanged completed units can be restored from the shared unit cache; the changed source and affected dependencies must recompile, and eviction, input/toolchain differences, cache admission and Cargo freshness decide actual hits. The old files and success/failure retention establish opportunity for reuse, not a guarantee or a measured count of hits. Check the retry’s emitted cache events and Cargo `fresh` records for actual reuse; a prior scheduler receipt hit (log line 206) pertains to the scheduler, not proof of descriptor emitter success.
