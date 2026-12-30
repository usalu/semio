# Active descriptor cache events

Read-only inspection, 2026-12-29; the active retry was not interrupted and no build was started. Its `🗑️generated/release-browser-descriptors-dec29-current-spr-ids.log:181–183,224,234–238` identifies cut `57a34f7fb826`, lane `qdc9c9a` and the same compiler image as the prior `q36d3cb` run.

The line `[cargo-snapshot] 0 compiled units read, 0 re-pointed at the current source tree, 0 dropped` is emitted by `announcedSnapshotRebaseV1` (`🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🔀️snapshot-rebase/🟦️.ts:104–137`). Its `scanned` count is the number of physical Cargo fingerprint dep-info files read in the current build directory before Cargo starts; it does not count shared unit-cache lookups. A zero there does not establish a shared-cache miss.

The actual retained event stream `/Users/ueli/.l/3f08/x/p-16c1dec9/m/u/x/qdc9c9a.jsonl` did show shared hits. At one sampled read it contained 139 `hit` events. For a concrete cross-run match, previous lane `q36d3cb` recorded a `publish` of `semio_framework_value_source_turn` key `70689f9f340659b6b1f71bd85dfd2595c14568163223245d28898823755a14d9`; the current lane recorded `hit` for that same key. At a later sampled read `y/lookups.jsonl` contained 180 `local-hit` and 10 `miss` rows for the current lane. These are changing, bounded, best-effort logs, not final build totals. Cargo’s `fresh:false` in a `compiler-artifact` record is its own lane freshness flag and does not disprove a wrapper cache restore.

The current lane shows a `proc_macro2` `bypass` with reason `no-artifact-messages` and a successful 92.7-second local command; another `proc_macro2` invocation later has a `hit` with key `7ff22436e7637efda282e0d4644d7587f0aea1d76486a7322c118171c8f14cda`. They are distinct invocations; crate name alone is not a unique unit key. The first is not evidence that the second missed, and the recorded bypass supplies no comparable key.

The existing wrapper has read-only `stats` and `churn` operator commands (`🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/📜️script.ts:510–527,543–547`). A checked working example is:

```sh
repo tools exec --light bun -- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/📜️script.ts --semio-unit-cache churn --root /Users/ueli/.l/3f08/x/p-16c1dec9/m/u --crate semio_framework_value_source_turn --limit 3 --language en
```

It reports recorded outcome and miss-reason counts and component differences; broad crate grouping mixes profiles, targets and attempts, so differences are not automatically this retry’s cause. The bounded `y/lookups.jsonl` rows provide lane, key, outcome, component digests, selected values and, only if enabled at launch, full trace; `x/<lane>.jsonl` gives per-unit events and bypass reasons. The operator’s attempt-filtered mode explicitly labels coverage incomplete because logs can rotate or truncate. Existing non-keyed bypasses cannot be explained by key comparison. No setting was changed on the active run.
