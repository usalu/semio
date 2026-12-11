# Dependency Store Wipe, December 8, 2026

## Verdict

`repo cache gc --idle` (pid 68557, started 11:10:05 CET) retired the whole dependency image `.cache/b/d`. Its child process pid 68626 took the exclusive image lease and the whole-retirement lease, detached the image at 11:10:13.95, and deleted the capsule. Another process (pid 66879) opened the partition at 11:14:21 and born a new empty image. The fix is that no whole-image retirement, reset or recovery may run while the image has a live consumer.

Two links of this chain are proven by logs. One is inferred from the code, because the evidence of the old state is gone:

| Link | Status |
| --- | --- |
| The retirement was a deliberate whole-image retirement by the gc child, not a refresh, a reclaim cycle or a boot recovery | proven (trace and unified log) |
| It was entered through `retireOversizeImagesV1` and `regrowElasticImageOutcomeV1` | proven by lease order and by the code (only this path takes `native-whole-retirement` after a nonwaiting exclusive probe) |
| The only guard, `nativeImageLinkedV1`, answered "not linked" | proven by contradiction (the retirement ran); the exact link state at 11:10 is not recoverable |
| Why the image counted as oversize | not provable: the old `image.json` was deleted with the image. The 2^35 byte unmap cap and the Nov 27 capacity change from 36 GiB to 32 GiB make an older, larger receipt the likely reason |

## Timeline (CET, UTC+1; the trace log counts epoch milliseconds)

| Time | Evidence | Event |
| --- | --- | --- |
| 11:10:05.596 | `.cache/f/runs/20261208T101005596Z-68557-4ounrs/run.json` | `repo cache gc --idle` starts. The run never records an end, its output is empty. |
| 11:10:09.864 | `GET-PROCEDURAL-3D-WORKING-END-TO-END/🗑️generated/trace.log`, pid 68626 | First lease trace of a child of the gc: it opens the lease partition and the diagnostics partition. |
| 11:10:10.499 - 11:10:12.741 | same log | Three shared reads of `native-fixed-image:.cache/b/d` (the bounded dependency collection). |
| 11:10:13.641 | same log | Exclusive `native-fixed-image:.cache/b/r`, a probe of the Rust image. |
| 11:10:13.648 | same log | Exclusive `native-fixed-image:.cache/b/d` with zero wait, the probe that `regrowElasticImageOutcomeV1` runs after its guards passed. |
| 11:10:13.692 | same log | Exclusive `native-whole-retirement:.cache/b/d`, then `partition-dependencies` opened under it. |
| 11:10:13.954 - 11:10:14.182 | `log show`, diskarbitrationd and kernel `AppleDiskImages2` | Two `disk unmount`, one `disk eject`, `removed disk` x4, launchd removes `com.apple.diskimagesiod`. The image is detached and no attach follows. |
| 11:10:29 | `.cache/f/sidecars/build-agent.log` | "the dependency store verified current but lacks the tooling compiler". |
| 11:11:20 | repo commands | Every command fails on `node_modules/typescript`. |
| 11:14:21.462 | trace log, pid 66879 | A new process opens `partition-dependencies`. |
| 11:14:22.8 | `log show`, diskarbitrationd | A new disk image is created and probed. |
| 11:14:25 | `.cache/b/d/image.json` | A new `fixed.dmg` with a new allocation `7ec99d17f5e462203e41873feb6b25e3`, owner `repository:dependencies-store`, 29,176,627,200 bytes; `storage-events.jsonl` holds only `reserved` and `committed` for it. |

What the evidence rules out:

- A refresh or reclaim cycle (`refreshNativeImageV1`, `reclaimNativeImageV1`) always attaches the image again on every exit path. The unified log shows no attach between 11:10:14 and 11:14:22.
- Boot or device-change recovery. The boot plan (`decideNativeBootFactV1`) only ever detaches leaked images, never removes a capsule. No boot recovery trace exists in the window. The Dec 7 reboot is not involved: the host had been up for 17 hours.
- Dependency generation retirement (`retirement` and `♻️retirement` modules). They remove generation directories inside a mounted store and cannot unmount it.
- Lane-shard reclaim: shards are disabled for the dependencies partition (`imageShards.enabled=false`).
- The LaunchAgents `tech.semio.fleet.compact` and `tech.semio.fleet.replica` do not run `cache gc`; their plists carry only environment and no cache argument. What scheduled the idle gc (35 runs since Dec 7) was not identified and does not matter for the cause: any caller of the idle collection reaches the same path.
- No boot or recovery trace line exists in the 11:09:50 - 11:15 window of the trace log (the only match is `rustup:bootstrap`).

## Root cause

Code path, in order:

1. `⌨️command/🟦️.ts` (`--idle`): `runIdleCacheCollectionV1` calls `collectDependencies`, `retireIdle`, then `reclaimImages(["rust","dependencies",...])`.
2. `reclaimImages` calls `retireOversizeImagesV1` with the `oversize` rule `repositoryPartitionOversizeV1` for `graph`, `rust`, `products` and `dependencies`. An image whose receipt capacity is above 2^35 bytes (the limit up to which macOS returns freed blocks) is retired whole "at the first quiescent moment and born again within the cap".
3. `regrowElasticImageOutcomeV1` (`♻️reset/🧰️maintenance`) asks `nativeRecomputableRetirementVerdictAtV1`. The verdict is `admitted` for any journal with exactly one committed recomputable allocation. A populated dependency store has exactly that: its allocation `repository:dependencies-store` covers the whole image whether it is empty or holds 1,327 packages. The verdict looks at the journal shape, not at the content.
4. The only protection against retiring a store in use was `nativeImageLinkedV1` -> `requireNativeImageUnlinkedV1`. It inspected one single path, `<checkout>/node_modules`, and admitted the retirement when that path was missing, not a link, or a link whose target did not exist. It never looked at the 1,213 other `node_modules` links, the six published scope pointers, the consumer records or the generations inside the mounted store. The same guard ran again inside `retireNativeFixedPlatformV1`, where it also passed.
5. `resetInactiveRepositoryCacheNamespaceV1` took the exclusive lease and `native-whole-retirement`, `retireNativeRecomputableCapsuleV1` detached the image and removed the capsule (backing file, receipt, mount directory). The gc process then ended without writing a result line (its run record is unfinished).
6. The next opener found no capsule and born a new image. Every link dangled.

The guard fails open by design in two places: a dangling link admits retirement (the test of the guard asserted exactly that), and an image that is not mounted shows an empty plain mount directory, so the content cannot be judged. Both made the one-path check an insufficient protection for a store that thousands of links resolve into.

Also found: `resetInactiveCachePartitionControlV1` (the inactive capsule reset used by the opener when a receipt shape is unsupported) had no consumer check at all.

## Fix

Schema first: `💾️storage/🧬️schema/🔣️.json` gains `ImageConsumerProtocol` (root link name, mount directory, generation pattern `^[a-f0-9]{20}$`, pointer and consumer directories and suffixes, the five consumer kinds).

`💾️storage/🌐️platform/📋️contract/🟦️.ts`:

- New `nativeImageConsumersV1(directory, mounted)` lists everything that still uses an image below `<checkout>/.cache/b/<id>`, reading names only:
  - `root-link`: the root `node_modules` points into the image and its target exists;
  - `detached-link`: it points into an image that is not mounted (a missing target there proves nothing);
  - in a mounted image only: `generation` (any `j/<20 hex>` directory), `pointer` (any `*.pointer.json`) and `consumer` (any `*.consumer.json`).
  - An inventory that cannot be read counts as present (fail closed). A dangling link into a mounted image is still no consumer, so a store that lost everything can be retired.
- `requireNativeImageUnlinkedV1` and `nativeImageLinkedV1` are now defined by that list. The first throws `Live consumer (<kind>) <path> uses the Native image ...` before anything detaches. It guards every whole-image retirement (`retireNativeFixedPlatformV1`, the image retirement, the gc pre-check in `regrowElasticImageOutcomeV1`).
- `♻️reset/🟦️.ts`: `resetInactiveCachePartitionControlV1` calls `requireNativeImageUnlinkedV1` first, so the opener's recovery reset also refuses while consumers exist.
- gc prints the outcome `linked` as "kept: it still has live consumers (a link of the checkout, a generation, a pointer or a recorded consumer)" in English and German. `oversizeRetirementDeferralV1("linked")` stays `never`, so the gc frees space inside the image instead of waiting.

Consequence: an oversize populated store stays oversize until its consumers are gone (the unmap cap means it cannot return freed blocks). That is the intended trade: refuse rather than lose the store.

## Tests

- `💾️storage/🌐️platform/📋️contract/🧪️tests/🧷️consumers.json`: 15 language-agnostic cases (layout, mount state, expected consumer kinds), including the incident replay (generation gone, link dangling, pointers and consumers left: expected `pointer`, `consumer`), tombstones and look-alike names, an unmounted image, a link into another image and an image outside the checkout cache.
- `🧪️tests/🧷️consumers.test.ts` builds each layout in a scratch checkout, compares the implementation with the expected kinds and with an independent oracle written in POSIX shell (`find`, `readlink`, `grep`, `[ -e ]`, sharing no code with the implementation), and checks that `requireNativeImageUnlinkedV1` refuses an image with a live consumer and admits an unused one.
- `🧪️tests/🟦️.ts`: the old test that asserted "a dangling link admits retirement" now asserts that a dangling link into an unmounted image is refused (`detached-link`) and that only removing the link admits retirement.

Results with `repo test-file`: `🧷️consumers.test.ts` 2 pass, 0 fail, 49 expectations; `🧪️tests/🟦️.ts` (the whole existing contract suite, including the changed test) 8 pass, 0 fail. `repo typecheck` of the three touched files was queued for more than 10 minutes behind the machine's memory floor and had not finished when this report was written; its output goes to `🗑️generated/store-wipe/typecheck.txt`.

## Open items

- The old receipt capacity and the exact state of the root link at 11:10 are lost with the image. If the next gc dry run prints "Would retire the oversize image dependencies", the image is still oversize and now refused with the new line instead.
- The gc result lines are written to stdout only; the run's `output.log` carried nothing. A retirement decision should be a durable audit row (like `.cache/f/local-outputs/audit.jsonl`) so the next incident needs no unified log.
- `repo cache gc --idle` runs are never finalized in their `run.json` (all 35 since Dec 7 say `running`). The state of a finished run is lost.
