# Rust Image Space: Root Cause, Fix, Verification (2026-12-10)

## Symptom

The Rust image (`.cache/b/r/m`, 40 GiB) repeatedly reaches 0 GiB free. Builds and tests then fail with "No space left on device" or LaneGrowthRefusedV1.
Observed state: lane `p693f5` (a `cargo test -p semio-os-mcp` lane) held 15 GiB, lane `p71e66` 8.6 GiB.

## Findings

1. Measured composition of the big lanes:
   - `p693f5`: 15 GiB in total, of which `debug/incremental` held 10-11 GiB and `debug/build` 4.9 GiB.
   - `p71e66`: 8.6 GiB in total, of which `debug/incremental` held 7.0 GiB.
   - So 70-80 % of a "verify" lane was rustc incremental sessions.
2. The running `rustc` of the lane (pid 12005) carried `-C incremental=<lane>/debug/incremental`, and the environment of the running `cargo` (pid 11885) had no `CARGO_INCREMENTAL`.
3. The policy already says verification lanes never keep incremental sessions: `unit-cache/🧬️schema/🔣️.json` `Policy.incremental` (default purpose `verify`, mode `off`, only `run` is `dev`/`on`). The TypeScript lane view (`compilerLaneEnvironmentV1` -> `laneIncrementalEnvironmentV1`) applies it.
4. The native Rust launcher (`repo cargo`, `🏗️build/⌨️command/🦀️cargo/🛤️session/🪝️hooks/🦀️.rs`, `attempt`) places the pooled lane and sets `CARGO_TARGET_DIR`, `CARGO_BUILD_BUILD_DIR` and the temporaries, but never set `CARGO_INCREMENTAL`. Cargo then used the dev/test profile default (incremental on for workspace members). The `repo test-rust` and `repo cargo --store=shared` paths go through this launcher. This is the root cause of the 10-15 GiB lanes.
5. Compounding effects:
   - The pool's byte accounting (`lane.size`, `PoolLane.bytes`, `plan_room`, `lane_expected_bytes`) deliberately excludes incremental sessions ("bounded by the collector's own incremental share"). The unexpectedly large incremental directories were therefore invisible to the lane quota and to the "a new lane needs N bytes" admission, so two or three concurrent lanes were admitted that together exceeded the image.
   - Every concurrent run gets its own private lane by design (no two Cargo processes share a build dir), so the duplicated bytes scale with concurrency: 3 jobs x (4.9 GiB build + 7-10 GiB incremental).
6. Image growth exists but cannot trigger on this host, correctly:
   - `decideDiskImagesV1` (disk-watermark) grows a hard-pressed Rust image only when `host.free - needed >= host soft watermark`. Darwin soft watermark is 25 GiB; the host had 23.04 GiB free, so no growth.
   - `growElasticImageInPlaceV1` / `elasticGrowthCeilingV1` additionally keep `max(25 GiB, 5 %)` free on the host and cap the Rust image at `elastic.rust.maximumBytes`. With 23 GiB free and the image already holding 39.7 GiB of host blocks, the ceiling is below the current size.
   - This is deliberate protection of a 228 GiB host that is 89 % full. Lowering those floors would trade image failures for host-wide failures, so the floors are unchanged. Growth is not available as a safe relief now.
7. Host-level reclaim is futile at this time (143 reclaims started, 134 futile) because the content is live lane state, not garbage.

## Fix

Demand reduction at the source, from the single policy that already exists, with no new knobs:

- `🏃️process/🦀️cargo/🛤️native/🛤️lanes/🧬️schema/🔣️.json`: the native subset of the unit-cache policy now carries `incremental` (identical to the full policy; the existing test `the_embedded_unit_cache_subset_equals_the_full_schema` enforces equality).
- `🏃️process/🦀️cargo/🛤️native/🛤️lanes/🦀️.rs`: new `incremental_environment(subcommand)`, the Rust twin of `laneIncrementalEnvironmentV1`.
- `🏗️build/⌨️command/🦀️cargo/🛤️session/🪝️hooks/🦀️.rs`: `attempt` sets the variable for the held lane next to the target and build directories, overriding the caller's environment and the profile exactly like the TypeScript path.

With incremental off, a test lane holds only `build` plus `deps` (about 5 GiB for semio-os-mcp instead of 15 GiB), the recorded lane size becomes the true size, and the pool quota and `plan_room` admission (refuse a new lane that cannot fit, make room by trimming idle lanes) see the real bytes.

Not done (out of scope, no safe change): raising image maximums or lowering host floors; sharing build artifacts across lanes (the shared content-addressed unit cache `m/u` already serves non-focus units across lanes, only the focus crates compile in the lane).

## Tests (language-agnostic)

- Fixture: `⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🌱️incremental-mode/🧪️tests/🔣️.json` (subcommand -> variable and value: test, build, check -> `0`; run -> `1`; none -> `0`).
- TypeScript: `.../🌱️incremental-mode/🧪️tests/🟦️.ts` reads it.
- Rust: `a_lane_follows_the_incremental_mode_of_the_policy_for_every_subcommand_like_the_typescript_twin` in `🛤️lanes/🧪️tests/🏊️pool/🦀️.rs` reads the same fixture.
- Third-party reference: Cargo itself defines `CARGO_INCREMENTAL=0` as the switch (the existing `🌱️incremental` process test compares the lane's sessions with plain Cargo).

## Verification

- `repo test-file .../🌱️incremental-mode/🧪️tests/🟦️.ts`: 5 pass, 0 fail.
- Rust test: see the status section below.

## Status

- Rust test (`repo test-rust -- semio-framework-repo-cargo-lanes::tests::a_lane_follows_the_incremental_mode_of_the_policy_for_every_subcommand_like_the_typescript_twin semio-framework-repo-cargo-lanes::tests::the_embedded_unit_cache_subset_equals_the_full_schema`): not yet executed. It sat in the host capacity queue ("Waiting for host capacity before starting") for over 40 minutes behind other agents' cargo and graph jobs on the 16 GB host (7-8 GB available, 3.3 GB floor), and a first attempt was cancelled by my own 590 s timeout. A background run may still be queued; its output goes to `🗑️generated/lanes-test.txt` (delete after use).
- `repo run repo-mcp:install` has not been run: the native launcher change lives in the installed `repo` binary, so the fix only takes effect after the Rust test passes and the binary is reinstalled. Until then new `repo cargo` lanes still grow incremental sessions.
- Current pressure: the Rust image recovered by itself to 14.69 GiB free (level ok) when the 15 GiB lane `p693f5` finished; `p71e66` (8.6 GiB, 7.0 GiB incremental) is another agent's lane and was left untouched. Growth is not safe now (host 23 GiB free, below the 25 GiB growth floor), so none was attempted.

## Next steps

1. Run the two Rust tests above when the host has capacity.
2. `repo run repo-mcp:install`.
3. Confirm with `du -sh .cache/b/r/m/u/l/*/debug/incremental` after the next test run that new lanes keep no `debug/incremental` directory.
