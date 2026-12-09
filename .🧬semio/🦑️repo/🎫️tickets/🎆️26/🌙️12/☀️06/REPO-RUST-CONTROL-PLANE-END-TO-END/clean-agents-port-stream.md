# Clean and Agents Port to Rust

## Changes
- New crate `semio-framework-repo-agent-clients` (`📚️library/🤖️agent-clients`): derives `.mcp.json` and `.codex/config.toml`, with write, check and usage. Texts are en/de.
- New crate `semio-framework-repo-workspace-cleanup` (`📚️library/🧼️workspace-cleanup`). Modules: tools (trait plus `SystemTools`), protection, local-outputs, candidate discovery, empty-folders, marker-only-folders, removal and command. Progress and cancellation are wired through `Control`.
- `agents` and `clean` are native verbs: `root.json`, `🌳️command-tree/🦀️.rs`, `🚦️verbs/🧼️workspace-verbs`.
- Removed from the registry, from the TS loader and from the package exports: the TS command classes, the shim re-exports, the `clean-ticket-runs` test and the `exact-cargo-laws` TS test.
- `clean test`, `clean taxonomy`, dependency-preservations and the cache prune stay in TS, reached through the new `🧼️workspace-cleanup/📜️script.ts` delegate.
- `repo ./📜️script.ts clean|agents` is now `repo clean|agents` in the root and test project.json, the README, the dashboard registry schema, the authority-bans law and the clean SKILL.md. Frozen fixtures were left untouched.

## Tests and oracle
- Agents: 6 tests against the existing TS fixture, plus the checked-in `.mcp.json` and `.codex/config.toml`. They passed.
- Cleanup: 5 tests, all passing. `plans_equal_the_oracle_plans` compares against plans produced by the TS implementation through `clean-oracle-harness.ts` on throwaway trees, written into the shared fixture. Cases: workspace-mixed (12 removals, 3 protected), empty-folders (3), marker-only-folders (1), and entry decoding, active builds, Windows names and incremental selection. Apply-matches-dry-run and cancellation-before-removal are covered too.
- Compile: the cleanup crate checks clean. The verbs crate compiles my modules. Its only error is in `📝️commit-verbs` (`Arc<dyn Fn>` mismatch at line 14, owned by the commit/micro-commit port).

## Not verified
- A native binary run, so no TS vs Rust timings. This is blocked by the `commit-verbs` error and by memory pressure.
- The entrypoint and command-tree tests, and the edited TS tests.
- The live checkout `--dry` run.
- A Rust test for the live-lease logic.

## Deviations
- localeCompare is approximated, there is no machine-state remap and no NFC normalisation.
- The TS empty-folders dry-run loop never terminates; the Rust version stops after the dry plan.
- The TS libraries still used elsewhere were kept: agent-clients (vite credential plugin) and the workspace-cleanup libraries.
