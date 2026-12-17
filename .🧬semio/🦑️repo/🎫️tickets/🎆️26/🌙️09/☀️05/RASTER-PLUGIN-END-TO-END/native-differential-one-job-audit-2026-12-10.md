# Native Differential One-Job Audit

## Correction from observed retry

Run `20261210T200318241Z-51628-gvem0x` retained `CARGO_BUILD_JOBS=1` in the case runner, nested repo Cargo and Cargo processes, yet the Cargo process had ten direct rustc children. The previous conclusion that setting this variable bounds this feature run is invalid. The observation counts processes, not confirmed concurrent active compiler work: the managed compiler broker can hold wrapper processes.

The managed Cargo child constructs its own jobserver from the admitted job count in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🦀️.rs:389`. Its capacity configuration also applies its admitted jobs variable and caps existing jobs arguments in `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🦀️.rs:328`. Exactly where this held run obtained its effective job count remains unverified. The feature runner has no exposed parallelism selector. Do not treat inherited environment as a proven bound.

## Explicit managed preparation fallback

The supported direct `repo cargo --parallelism=1` path explicitly supplies Cargo `-j 1`; it can build the generated host with the same `sut` feature. The ticket input `raster-parity-direct-2026-12-10.py` requires a successful Cargo JSON stream naming the matching manifest and host executable; it validates the recorded feature and fixture hashes, executes the host under `repo capacity run`, and compares all 47 scenario projections with the independently recorded Python oracle. The host source, materialized manifest and recorded plan must also be verified current before treating a replay as exact-source evidence. It is an independent replay, not an official complete `test-file` receipt. No new build or replay was started during this audit.

## Retained run 20261210T200318241Z-51628-gvem0x

Case root: `.cache/b/o/m/tests/e2885f2bbe3d7a8b08e328b9/413a509b6d98c008`. The generated host is `hosts/test-s-plugins-raster-artifacts-raster-standards-1-subsets-any-800d3c-🖨️mutate-raster-1-subject-rust/Cargo.toml`; the Rust plan is `work/test-s-plugins-raster-artifacts-raster-standards-1-subsets-any-800d3c-🖨️mutate-raster-1-subject-rust/📋️plan.json` and the Python output is `results/test-s-plugins-raster-artifacts-raster-standards-1-subsets-any-800d3c-🖨️mutate-raster-1-oracle-python/📤️results.jsonl`. Plans name 47 scenarios, 43 inputs and feature hash `c63547890a8be5054da2fdd767762865`.

The generated manifest and main reference `/Users/ueli/.lv/o/3f08/s/repo-4`. Its present receipt confirms digest `sha256:2d13bad041636fd9b5c597e7348f885481bce0cc607a11a2ff8c49739fc59e1f`; the slot is recyclable after its run, so a later command must obtain a supported hold and recheck identity. The managed one-job preparation is `repo cargo --store=shared --configuration=prototype --parallelism=1 -- build --manifest-path '<case root>/hosts/test-s-plugins-raster-artifacts-raster-standards-1-subsets-any-800d3c-🖨️mutate-raster-1-subject-rust/Cargo.toml' -p semio-test-host--mutate-raster-1 --bin host --message-format json --features sut`. Preserve its Cargo JSON output for the direct replay input; this is a replay rather than an official feature-run receipt.

The retained run output explicitly truncates Cargo diagnostics, displaying only warnings; no full compiler diagnostic was found in the retained case files. Exit 101 is not evidence of its cause. No build was started during this inspection.
