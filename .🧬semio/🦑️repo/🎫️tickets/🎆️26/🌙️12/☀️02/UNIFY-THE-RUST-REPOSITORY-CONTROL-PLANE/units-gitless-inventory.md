# Compilation-unit sources on Git-less replicas

## Repository boundary

The public command previously selected an enclosing worktree's Git index when the explicit source root had no Git metadata. The reproducer returned a valid JSON plan with zero units even though the fixture contained Python sources. A replica can also contain a replicated `.git/HEAD` without a local index.

The command now chooses the existing language-specific Git pathspec query for a source root with a local index, including linked worktrees. A Git-less source root uses a names-only Rust worker over the physical directory selected by the command. The worker takes the type of sources from the authored unit policy, observes the replica's root ignore file, and excludes links, reparse points, nested repositories and local-only outputs. It checks cancellation during traversal and uses the existing finite owned process capture. The graph projection worker retains its filesystem-free contract. When the Rust reader refuses a policy expression or cannot produce a complete bounded inventory, the existing replica scanner applies the exact policy and reports its source through normal build progress.

## WIT capture correction

The preserved historical WIT plan contained 14 units and 14 unique WIT paths. A complete unfiltered Git inventory from the current checkout contained 324,990 paths and 53,027,769 bytes. Restricting that stream to its first 8 MiB gives exactly the 14 historical WIT paths. The first 16 MiB gives the same set because no WIT record falls between those boundaries. All 29 remaining WIT paths fall at byte offsets of 21.85–50.91 MB. The captured prefix therefore explains the earlier omission. This comparison alone cannot distinguish the two boundaries.

The current complete Git inventory, the selective indexed pathspec and the physical Rust worker agree on all **43 WIT source paths**. The public indexed plan resolves them into **27 units**. All 14 earlier units remain present and 13 valid packages now appear. The corrected Rust and reference planners still derive their results from the same source set.

## Verification

The public optimized CLI used the native path on an explicit source root with a partial `.git` and no index. The test drove Python planning, compared all six typed language inventories against the replica scanner and validated the worker payload with Ajv. An additional POSIX ignore class selected the replica fallback and returned the identical Python plan. It also checked that a linked directory outside the replica, nested Git sources and local-only output were absent. All 11 existing unit-command tests passed. The internal Rust test checked cancellable traversal, overflow and case-collision handling on macOS and the disconnected ARM64 Linux guest. Windows GNU cross-check passed. Native Windows execution remains unverified.

An unindexed scan of the actual checkout returned all 43 WIT paths in 14.65 seconds with the optimized worker. The initial Rust version took 16.47 seconds. The optimized worker delays full ignore matching for irrelevant files while still checking relevant sibling collisions. The physical scan must inspect the directory tree once. The historical selective Git query took 13.1 seconds with an index. [Linux runner](run-linux-guest.py)
