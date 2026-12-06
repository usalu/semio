# Developer Help and Documentation Audit

The CLI README now illustrates native stdio MCP with both repository and language flag positions and explains the `--dry-run` workspace initialization. Frozen global-port candidate `0371b799d24e` returned exit 0 for both `repo --lang=en --repo=. mcp --dry-run` and `repo mcp --repo . --lang=de --dry-run` without opening a client pipe.

The dashboard README’s claim that the Repo executable does not depend on the dashboard crate contradicted `⌨️cli/📦️packages/🦀️rust/Cargo.toml` and the native activity publisher. It now states the actual dependency and explains same-user, same-workspace read-only agent activity and its lifetime.

`bench latency --help` omitted authored `build-routes` and `missing-target` IDs. The bilingual operations catalogue and its language-neutral snapshots now name all nine budgeted IDs and the two corresponding commands. An independent test compares both rendered language lists with the actual neutral budgets. It failed before the change and passed afterward. The Stage cargo root-option and subcommand snapshots also now match the concurrently established authored Stage functionality. The full bilingual command/subcommand snapshot plus parity checks passed: two tests and 217 assertions. Frozen binaries retain earlier embedded help until relink. No dashboard was launched.
