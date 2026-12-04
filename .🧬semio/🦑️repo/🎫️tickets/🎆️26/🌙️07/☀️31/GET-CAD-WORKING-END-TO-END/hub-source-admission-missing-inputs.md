# Hub source admission missing inputs

The authenticated Hub request recorded `graph: plan answered and verified` and then repeatedly refused source admission because `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📥️inputs` vanished. Current live `🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🟨️.mjs` contains a static import of `./../../../../📥️inputs/💾️storage/🟨️.mjs`; resolving it relative to that file reaches exactly that absent library-level directory. The correct existing source path resolves from `../../../📥️inputs/💾️storage/🟨️.mjs`; the adjacent native doc reference already names that location. The import supplies `projectSourcePathV1` to `libraryRootV1`.

The inspected live file SHA-256 is `ec32df865931ebac36fc01d35a8c12169805b9d835a29dc7a1123d9b6706a114`. The current request explicitly reports digest `f02805f31aba` while reading the working tree; that digest is not a held immutable source receipt, so it cannot establish that the exact current bytes were captured at the failure instant. Comparing the actual issued source-closure row/hash or observing the owned retry after the responsible source fix would establish the linkage. No source, active request or graph process was changed in this audit.

## Repair and current verification

The coordinator corrected the static import to reach the existing build input storage module. A Bun resolution probe failed against the original literal and then loaded both the named storage export and the complete script-input provider after correction. The four existing producer-path and unresolved-workspace-import tests passed with 15 assertions. The corrected file SHA-256 is `e963731171d16f761c8645a0abba0cbc2002e290bcb4f48aaf835dfb203d1a33`.

Hub received an authenticated graph plan answer before source admission. After the missing-directory retries its owner remained live and started another graph inventory. There is no completed source admission or Vitest verdict yet. The normal Dev CAD launcher moved through the graph-generation handoff, briefly waited for host memory, then reported two loads queued for the occupied one-slot graph pool. Port 6020 remains closed. Strict Stdio has dispatched its existing native registration command.

An independent observer fix keeps exhaustive packed fact-check progress within the contiguous verified prefix even when validation continues to report later stale rows. The new Python-oracle case reproduced the leap across the first stale row before the change. The two focused observation and graph-report suites passed all 14 tests with 212 assertions after it.

The full module-graph test independently matched Python reachability across cyclic imports, optional imports, resources and selector changes. It also checked that concurrent graph reads share the same nodes and return the same answer as serial reads. Both cases passed with 18 assertions. This is resolver coverage for the repair, while the actual Hub source-admission retry remains live.
