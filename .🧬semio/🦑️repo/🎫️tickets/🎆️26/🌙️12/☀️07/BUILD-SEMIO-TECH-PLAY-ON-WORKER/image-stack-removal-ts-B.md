# Image stack removal, TS cluster B (storage/enforcement + bootstrap tools)

Nothing was run: no tests, no typecheck, no cargo. Syntax only (`transpileModule`) on the edited TS files.

## Done
- `📦️budget`: elastic, images, shard, regrow/reclaim/headroom code deleted. `🟦️.ts`, `🔣️policy.json`, `🧬️schema/🔣️.json` and the Rust reader `🦀️.rs` slimmed in parity. `usableBytes` is gone, `filesystemBytes` replaces it. The `existing` param is gone. The Rust callers in `🏪️store/🔒️custody` were renamed.
- New `📦️budget/📌️receipt/🟦️.ts`: `pinnedPartitionCapacityV1` (receipt `maximumPhysicalBytes` else declared). It is a separate module to avoid an import cycle with enforcement.
- `♻️reset` reduced to namespace reset + notices (no inactive capsule, recovery, volume, lane, headroom, maintenance, tests). `🔄️refresh` deleted.
- Opening, store, reservation, paths, full, nx graph, compiler lose elastic/floor/need calls.
- Retention tests, asset-publication kernel stub, compiler capacity test, bazel readiness (`imageTool`, `darwinImageTool`, hdiutil row) and caller-root test fixed.
- `⚡️caching` project/suites/texts: `test-cache-reset`, the `cache-reset` suite, two wait/signal paths and 10 dead texts removed.
- Dependencies partition reads `filesystemBytes`.

## Edits outside cluster
- `🏗️build/⌨️command/🏃️task/🤝️shared/🟦️.ts` (regrow phases removed, graph.collect phase added).
- `🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts` (`recoverBacking:async()=>false`).

## Still referencing deleted things (not mine)
- Elastic: A `🏃️process/💾️state/🧪️tests/🔬️parent-envelope.test.ts`; C cargo unit-cache placement tests and `🏊️pool/🧩️image`, `📏️incremental/🏎️bench/🛰️fleet/🏃️runner`, `📥️inputs/💾️storage/🟨️.mjs`, bazel `🎬️scopes/🔣️.json`.
- Deleted reset/budget exports: `🧹️cache-gc/{⌨️command,🏃️runner,🚰️drain}`, `🧺️fleet-collect/🔌️real`, `🌡️host-capacity/🧹️disk-recovery/{🖼️image-slack,🔌️real}`, `🚀️bootstrap/⌨️cli` (+ `💽️image-recovery/grow.test.ts`), `🧪️testing/🧫️private-repository` (A).
- Path lists naming deleted tests: extracted-function, literal-deadlines, `⚖️laws` ledger/allowlist, leases `🧭️sites.json`, statfs `🆓️unknown` fixture.
- `🏗️resident/…/🟨️.mjs` uses `fullImageOfV1` (still exists, now a no-op for directory partitions).
- Coupled to parent-owned `🍎️image`: `📤️publication/🧪️tests/🏗️native-build/*`, `🏪️store/🧪️tests/📥️phase/📋️callers.json`, `🧱️fixed` and `fixed.dmg` residuals.
- Machine ledger `hostSharePercent` (💾️storage/🧾️ledger/🎚️machine) is a separate, kept concept.
- darwin-only image tests were deleted.
