# Rust image envelope: growth, eviction and host share (final design, Dec 11)

## Cause

1. `LaneGrowthRefusedV1` (`ELANEGROWTH`) on `@semio-tech/puzzle-plugin:wasm:prototype`: the reserved default lane `d` is never evicted by the pool (`pool.reserved`), pool lanes `p*` are trimmed by idle quota and age, so the wasm crate set (about 18 GiB settled) got a fresh private lane needing about 22.7 GiB while the 96 GiB image had 8 to 10 GiB free.
2. The envelope could not grow: growth, shards and regrow existed only on macOS; `growNativeDirectoryV1` was never called. The 96 GiB is a static policy value (`partitions.rust.capacityBytes`) pinned by the receipt, not derived from the host disk.
3. Growing inside a running command is unsafe: holders pin the anchor and receipt stamp (`receipt changed`). Growth is only safe under the exclusive `native-fixed-image:<dir>` lease at a quiescent point.
4. Follow-up 1 (`Closed repository cache partition declaration required` right after an `envelopeGrown` line): the budget schema capped the total `maximumBytes` at 256 GiB (and `capacityBytes` / `maximumLogicalBytes` at 96 GiB for the partition). The grown rust image (160 GiB) plus the elastic growth of graph, products and dependencies pushed the resolved total (policy 192 GiB plus the grown deltas) above 256 GiB, so every later `repositoryCacheBudgetV1` refused the declaration. The growth had committed an envelope the next command could not open.
5. Follow-up 2 (policy): the image never enforced its envelope. The unit collector is pressure driven (free bytes of the image) and the image is a sparse file on the host disk, so a declared envelope larger than the host share never produced pressure: lane `d` grew to 151 GiB in a 128 GiB envelope and filled `/home`. Growing the envelope after the fact only chased that growth.

## Final design

All pure rules live in `🦀️cargo/🗃️unit-cache/🧹️gc/🔮️growth/🟦️.ts`, authored in `🧬️schema/🔣️.json` (`growth`), with vectors in `🧪️tests/📈️lane-growth/🔣️.json`.

- `planEnvelopeEvictionV1`: the held envelope is `min(declared, envelopeCapBytesV1)` (an image declared above its host share is held to the share, because a declared capacity cannot shrink); when the fill reaches `envelopeEvictAboveBasisPoints` (85 percent) of it, evict `used - held * envelopeEvictToBasisPoints (70 percent)` bytes. On this host the cap is 129 GiB (30 percent of 465 GB), so the 160 GiB image is evicted from 110 GiB of fill on.
- `planEnvelopeGrowthV1`: only the missing bytes (from `envelopeDemandBytesV1`, the largest settled crate set), rounded up to `envelopeAlignBytes` (1 GiB), clamped to `envelopeHostShareBasisPoints` (30 percent) of the host volume total, refused when the host would keep less than 20 GiB free after the filled envelope.
- `repositoryEnvelopeAcceptedV1` (budget module): the budget itself judges a target capacity before it is committed (the declaration is built by the same `resolvedDeclarationV1` the budget reads), so no growth leaves an image the next command refuses.
- Budget schema: the total ceiling and the rust partition caps are 1 TiB (host share and the host floor are the real bounds now, no longer an arbitrary 256 GiB sum).
- `growDirectoryEnvelopeV1` (`📦️budget/📥️opening/♻️reset/🌱️envelope/🟦️.ts`) at the quiescent `rust.envelope` phase of `maintainTaskStoresV1` (start of every `repo run`):
  1. evict first through `reclaimUnitStorageV1` (the native `cargo-unit-hashes` collector: stale unit hashes, idle incremental sessions, least recently used units; lock-aware, so it never takes what a running compiler holds; it covers the reserved lane `d`), outside the exclusive lease because the collector takes its own leases;
  2. then, only for the demand that is still missing, plan the growth, ask the budget whether it reads the target, take the exclusive queued lease (bounded wait) and call `growNativeDirectoryV1`;
  3. report `envelopeEvicted`, `envelopeGrown` or `envelopeCapped` in the caller language (en, de).
- `admitLaneGrowthV1` is unchanged (reclaim, then refuse); it never grows the envelope.

## Answers

- Fresh lane: lane `d` is reserved and never evicted; `p*` lanes are trimmed by quota and age.
- Elastic growth: now exists on linux/windows for directory partitions, at quiescent points, bounded by host share and host floor.
- LRU eviction before refusing: it already ran in admission; it now also runs at every run start for the whole image, including lane `d`, driven by the envelope fill and not by free bytes of a sparse file.
- 96 GiB: static policy value, not derived from the host; stale. The cap is now a share of the host volume.

## Limits

- Eviction runs at the start of a run (quiescent for the image lease) and is lock-aware: while another command holds profile `d` the collector reports "in use or locked by a compiler" and leaves its hashes, so a host with permanently busy lane `d` still relies on the host-share cap and on the next quiescent moment. Eviction between units of a running build is not implemented.
- An image already declared above its share (here 160 GiB on a 465 GB disk, share cap 129 GiB) is never raised again and is evicted to 70 percent of the cap; its declaration cannot shrink until its governed recreation, but its fill is held to the cap.

## Tests

- `🧪️tests/📈️lane-growth/🟦️.ts` (12 pass): 13 envelope growth vectors (schema, TypeScript, Python `🐍️.py`, SQLite), 8 eviction vectors (three for the over-cap image: 125 GiB fill evicts 34.7 GiB, 100 GiB evicts nothing, the 151 GiB fill that filled /home evicts 60.7 GiB), 6 budget vectors including the 160 GiB case that failed (the real `readRepositoryCacheBudgetV1` agrees with Python and SQLite sums), policy marks.
- `📦️budget/📥️opening/♻️reset/🌱️envelope/🧪️tests/🟦️.ts` (4 pass): grow once in whole GiB with content kept, held, host floor, unknown host, plain directory, eviction before growth (en/de), eviction only, share cap with message, budget refusal keeps the capacity.
- `📦️budget/🧪️tests/🟦️.ts`: ceiling fixture moved to the new 1 TiB ceiling (4 failures remain from the unrelated `original-captured-runtime-entry-provider-required` harness error).

## Touched files

Under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/`: `⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🔮️growth/🟦️.ts`, `⚡️caching/🦀️cargo/🗃️unit-cache/🧬️schema/🔣️.json`, `⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/📈️lane-growth/{🟦️.ts,🔣️.json,🐍️.py}`, `⚡️caching/💾️storage/🔒️enforcement/📦️budget/{🟦️.ts,🧬️schema/🔣️.json,🧪️tests/🟦️.ts,🧪️tests/🧫️fixtures/🔣️.json}`, `⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🌱️envelope/{🟦️.ts,🧪️tests/🟦️.ts}`, `…/♻️reset/🧰️maintenance/🟦️.ts`, `🏗️build/⌨️command/🏃️task/🤝️shared/🟦️.ts`.

## Verification

- `capacity run` outage (Closed declaration): fixed by the 1 TiB schema ceiling and a fresh seal; `repo capacity run -- true` was admitted at 14:13.
- `pjs-run-2a-memory.log` (first run of the final eviction-free design): passed lane admission and the Closed declaration check, no `LaneGrowthRefused`, no `[repo cargo] image` envelope line (no growth needed); the wasm `cargo build` of `puzzle/board` then failed because the host memory grant growth was cancelled (swap churn, load 11), a host-capacity cause, not an image or puzzle cause.
- `pjs-run-2.log` (final code with the cap-held eviction): started 14:42, still in progress at 15:58 (3800 s, capacity queue and graph read); outcome not known when this was written. Check it for `LaneGrowthRefused`, `Internal error`, `ended with exit code`.
