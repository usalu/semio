# Fleet readiness regressions: closed-workspace cut and standing degraded readiness

## 1. workspace stage: `manifest path ... .cache/w/<hash>/...Cargo.toml does not exist` (g1-m11, g1-m15)

Cause. `.cache/w/<hash>` is not a source snapshot: it is the closed Cargo workspace mirror of `🏗️build/🦀️cargo-closure` (symlink mirror of the checkout plus a generated `Cargo.toml` and pruned `Cargo.lock`, named by digest, completed by the marker file `<hash>.complete`). The native planning capture (`cargo:planning-capture`, `closeCargoPlanningV1`) hits it for `framework-rs:generate`.
Evidence: the partition census of g1-m15 (`partitions.json`, `cache/w`) lists only `.closures` and three `*.complete` markers (directories: 1), g1-m11 lists the marker `9261e562f5.complete` without a directory `9261e562f5`. So the mirror directories were removed (disk pressure sweeps, the fleet is nearly full) and their tiny marker files stayed.
Bug: `materializeClosedWorkspaceV1` trusted the marker alone (`if(existsSync(marker)) return`), so every later run got a path into a directory that no longer exists, deterministically, until the digest changed. The live `🧰️framework/📦️packages/🦀️rust/Cargo.toml` was never at fault; local reproduction of the closure and mirror (263 crates, workspace `🧰️framework`) yields a complete mirror.
Fix: `mirrorIntactV1` checks the generated manifest and lock and every directory entry of the chain; a marker whose mirror is not intact is removed together with the directory and the mirror is built again.

Files: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️cargo-closure/🟦️.ts`, `.../🦀️cargo-closure/🧪️tests/🟦️.ts` (new real-Cargo test: sweep removes the directory, marker stays, mirror is rebuilt and `cargo metadata` loads its manifest).

## 2. g1-m03, g1-m13, g1-m17 lost ready

Cause. Degraded readiness (`🩹️degraded`) is keyed to the digest the failure was recorded for. When a landing changes the digest, `readyFailureAppliesV1` is false, so the degraded verdict is null, and the first stage that then passes erases the failure and resets `attempts` to 0. Meanwhile the refresh rule (`readyRecentStaleV1`) requires every stale stage, including the failing stage (`tools`) and the stage it skips (`workspace`), to have a success younger than 7 days; those stages have none, so the worker is not refreshing but running with `ready: false` ("inputs-changed" on repo-mcp, g1-m13) until the failing stage has failed three times again. m03/m17 had already returned to degraded ready by then.
Fix: the supervisor records a standing (`standing: {stage, atMs}` in the local ready state, refreshed hourly while degraded, policy `standingRefreshMilliseconds`). While the standing is younger than 7 days, the failed stage and its skipped stages are exempt from the 7-day evidence rule in `readyRefreshV1` and `readyFirstV1` (they still run, in order, while the worker stays `ready` and `refreshing`). The standing is cleared when every blocked stage is current again.

Files: `.../🛰️sidecar/🚦️ready/🟦️.ts`, `.../🚦️ready/🩹️degraded/🟦️.ts` (`readyDegradedBlockedV1`), `.../🚦️ready/🧬️schema/🔣️.json`, tests `.../🧪️tests/🌅️first-ready/{🟦️.ts,🔣️.json,🐍️.py}`, `.../🧪️tests/🔄️refresh/{🟦️.ts,🐍️.py}` (Python oracle now reads its payload from stdin: the larger grid exceeded the argument limit).
