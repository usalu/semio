Top 3 by invalidation cost: semio-framework-value-clone-source (13196), semio-framework-value-native-receiver-protocol (13004), semio-framework-value (12920)

# A33 Facade Churn Audit (wave 1203)

Static audit, read-only. No repo file was edited, no build was started. Source of the claim: `W/worker-feedback-wave-11.md` row 10 ("extern churn in 83/64/63 miss lines"). Those miss-line counts live in worker cache logs, not in the repo or git, so they could not be reproduced here. This audit measures the structural side only.

## Method

1. Facade crates (`🧰️framework`, Cargo package names): `semio-framework-value` (`🌱️value/📦️packages/🦀️rust`), `semio-framework-job` (`🧵️job/📦️packages/🦀️rust`), `semio-framework-kernel` (`🎠️kernel/📦️packages/🦀️rust`). Leaves are the crates they depend on through the feature tree.
2. Dependency graph from all 4846 tracked workspace `Cargo.toml` files (excluding tickets). Path deps and `{ workspace = true }` deps resolved through `[workspace.dependencies]`. Runtime edges = `normal` + `build`. Dev-dependency edges are not inherited by dependents and are excluded from transitive counts (reported separately as `rev_dev_direct`).
3. Change frequency: `git log --since=14.days --no-merges -p` over `*.rs` and `*Cargo.toml`. Each changed file is owned by its longest-prefix crate directory. Counted per crate: distinct commits touching it, and distinct commits with at least one `+`/`-` line whose content starts with `pub`.
4. Cost = commits14d x transitive runtime dependents (invalidation cost, crate granularity).

Scripts and intermediate output: `T/🗑️generated/A33/` (`crates.py`, `graph.py`, `analyze.py`, `split.py`).

## Ranking: top 10 by cost

| # | Crate | Rev direct | Rev transitive | Commits 14d | Pub commits | Pub lines / lines | Cost |
|---|---|---|---|---|---|---|---|
| 1 | semio-framework-value-clone-source | 9 | 3299 | 4 | 3 | 48 / 150 | 13196 |
| 2 | semio-framework-value-native-receiver-protocol | 10 | 3251 | 4 | 1 | 4 / 59 | 13004 |
| 3 | semio-framework-value | 1549 | 3230 | 4 | 3 | 6 / 9 | 12920 |
| 4 | semio-framework-value-native-owned | 293 | 3241 | 3 | 2 | 6 / 84 | 9723 |
| 5 | semio-framework | 672 | 908 | 9 | 8 | 34 / 47 | 8172 |
| 6 | semio-framework-replication | 86 | 1958 | 4 | 3 | 18 / 25 | 7832 |
| 7 | semio-framework-pack-json | 2002 | 3101 | 2 | 0 | 0 / 8 | 6202 |
| 8 | semio-ui-contract | 212 | 1872 | 3 | 0 | 0 / 5 | 5616 |
| 9 | semio-os-kernel | 785 | 1091 | 5 | 3 | 5 / 11 | 5455 |
| 10 | semio-framework-job | 164 | 1929 | 2 | 0 | 0 / 3 | 3858 |

## The three facades

| Facade | Rev direct | Rev transitive | Own commits 14d | Own pub commits | Own cost | Pub-only cost (pub commits x rev transitive) |
|---|---|---|---|---|---|---|
| semio-framework-value | 1549 | 3230 (67 % of workspace) | 4 | 3 | 12920 | 9690 |
| semio-framework-job | 164 | 1929 | 2 | 0 | 3858 | 0 |
| semio-framework-kernel | 4 | 911 | 0 | 0 | 0 | 0 |

Kernel facade: no churn in the window, so its cost is 0 regardless of its 911 transitive dependents. It is not a split candidate on this data.

## Facade amplification (upper bound)

For each leaf L that a facade F depends on, "facade-only dependents" = transitive dependents of L that reach L only through F (computed by removing F from the reverse graph). A consumer that uses only L and depends on F is counted here. Moving such consumers onto L directly removes them from the blast radius of changes to other leaves, so these numbers bound the saving.

- value: sum over churning leaves of (commits14d x facade-only dependents) = 4945, across 10 leaves. Largest: `value-paged` (1 commit, 3230 facade-only), `value-native-receiver-protocol` (4 commits, 114), `value-clone-source` (4 commits, 86), `value-native-owned` (3 commits, 114).
- job: 263 across 15 churning leaves.
- kernel: 16 across 9 churning leaves.

Facade-own churn (value 12920, job 3858) is not removed by moving consumers; it is removed only by stopping the facade from changing.

## Recommendation (largest reduction first)

1. Stop public-surface churn in `semio-framework-value`. Its own cost is 12920 and 9690 of it comes from commits that change `pub` lines. Every re-export edit invalidates 3230 transitive crates. Move the re-export list into a frozen thin layer, or move the feature-leaf definitions out of the facade and have consumers name leaves. This is the single largest reducible term.
2. Split consumers of `value` off the facade where they use one leaf. Upper bound 4945 cost units, concentrated in `value-paged`, `value-native-receiver-protocol`, `value-clone-source`, `value-native-owned`. Realisable only where the consumer stops depending on the facade; check actual `use` paths per consumer before editing.
3. In the two top leaves (`value-clone-source`, `value-native-receiver-protocol`), the churn is mostly in `pub` items (48 of 150 changed lines in clone-source). Moving frequently changing `pub` items into a sibling leaf with few dependents keeps their blast radius out of the 3300-crate set.
4. `semio-framework` (rank 5, 9 commits, 8 with pub changes) is the most churned crate in the window. Its cost is smaller only because its transitive count is 908. Treat as a second-tier candidate after the value work.
5. Job facade: low priority (263 upper bound, no pub churn). Kernel facade: no action on this data.

## Caveats

- The 14-day git window has only 16 commits. Counts are thin and undercount live work. `git status` shows 1102 uncommitted `.rs`/`Cargo.toml` entries in the shared worktree; none fall in the three facades, and the dirtiest crates in the top 10 are `native-receiver-protocol` (1), `replication` (2), `native-decoding` (2), so ranking is stable but magnitudes are lower bounds.
- Crate-granularity invalidation. No symbol-level check of which consumers use which leaf, so facade-only numbers are upper bounds.
- 48,622 dependency references are external or unresolved (registry crates); excluded from the graph.
- `pub` counting: `+`/`-` lines whose content starts with `pub ` or `pub(`, indentation ignored.
