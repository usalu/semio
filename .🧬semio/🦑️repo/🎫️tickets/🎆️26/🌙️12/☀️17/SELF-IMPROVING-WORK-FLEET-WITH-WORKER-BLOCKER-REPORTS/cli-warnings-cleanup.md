# 🧹 CLI Warnings Cleanup

Scope: `cargo check -p semio-framework-repo-cli-verbs -p semio-framework-repo-cli`, 46 warnings (44 + 2) before, 0 after. Both crates still compile, and their test targets (`--tests`) still type-check.

Paths below are relative to the repo root.

## Changed files

Products (`🧰️framework/🛍️products/🦑️repo/🔨️modules/`):

- `⌨️cli/🧭️repo-cli/🚦️verbs/🔎️query-verbs/🦀️.rs`: removed unused `json` import.
- `⌨️cli/🧭️repo-cli/🚦️verbs/🧩️system-verbs/🦀️.rs`: removed unused `Value as Json` import.
- `⌨️cli/🧭️repo-cli/🧰️tools/🚀️exec/🦀️.rs`: removed unused `OsString` import (re-added as `#[cfg(test)]`, the test module uses it); shortened `capacity_observation::` path.
- `⌨️cli/🧭️repo-cli/🧰️tools/🚀️exec/capture.rs`: shortened `Cell::new`.
- `⌨️cli/🧭️repo-cli/🧰️tools/✅️verify/🦀️.rs`: shortened `Report` path (2 places).
- `⌨️cli/🧭️repo-cli/🏃️script-runtime/🦀️.rs`: shortened `Value` path.
- `⌨️cli/🧭️repo-cli/🚀️run-and-projection/🦀️.rs`: `run_with` gated with `#[cfg(test)]` (only test modules call it).
- `⌨️cli/🧭️repo-cli/🏃️script-runtime/🅿️parking/🦀️.rs`: removed never-read `requester` field from `Names`.
- `⌨️cli/🧭️repo-cli/🏃️script-runtime/🅿️parking/🚪️door/🦀️.rs`: dropped the `requester` initializer.
- `⌨️cli/🧭️repo-cli/🏃️script-runtime/🅿️parking/🧪️tests/🦀️.rs`: dropped the `requester` initializer.
- `📚️library/🏗️build/🗂️queries/current_plan.rs`: shortened `PathBuf::from`.
- `📚️library/🏗️build/⌨️command/🛂️admission/🦀️.rs`: `contract_admitted` gated with `#[cfg(test)]`.
- `📚️library/🏗️build/⌨️command/🛂️admission/🤝️compatibility/🦀️.rs`: `#[allow(dead_code)]` on `policy` and `project`. Both are used by the launcher and host-capacity includes of this shared file, so they cannot be deleted.
- `📚️library/🏗️build/⌨️command/🛂️admission/🔁️reinstall/🦀️.rs`: removed unused `follow_installation`; `HealMode::Follow` gated with `#[cfg(test)]`.
- `📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🔗️unit-cache/🦀️.rs`: removed unused `PathBuf` import; `'_` lifetimes on `Chain`.
- `📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🦀️.rs`: removed unused `platform` local, unused `root`/`is_fresh` methods; `STORE` gated with `#[cfg(test)]` (tests use it); shortened `std::sync::Arc` paths.
- `📚️library/🏗️build/⌨️command/🦀️cargo/🎚️test/🦀️.rs`: removed unneeded `mut`.
- `📚️library/🏗️build/🩺️doctor/⌨️command/🦀️.rs`: `Cancelled` made `pub(crate)` (fixes private_interfaces).
- `📚️library/🏗️build/🩺️doctor/🔎️probes/🦀️.rs`: shortened `fs::canonicalize`.
- `📚️library/🏗️build/🧩️units/🐹️go/🪆️suite-port/🦀️.rs`: shortened `sha256_hex` path.
- `📚️library/🏗️build/📏️incremental/🏎️bench/⏲️latency/⌨️command/🦀️.rs`: `version::selected_repository()` path.
- `📚️library/🏗️build/🛰️serve/🧮️core/🦀️.rs`: `Record` accessors `started_at_ms`, `supervisor_pid` and `child_pid` gated with `#[cfg(test)]` (the serve tests call them).
- `📚️library/⚖️laws/ordered_json.rs`: `Formatter<'_>`.
- `📚️library/⚖️laws/🧰️direct-tool-declarations/extract.rs`: removed unused `Finding` and `findings`; removed unused `Policy` import.
- `📚️library/⚖️laws/🧰️direct-tool-declarations/document.rs`: removed unused `Document::scan`.

Framework (`🧰️framework/🔨️modules/`):

- `🏃️process/🏗️build/🏠️machine-state/🦀️.rs`: `identity` got `#[allow(dead_code)]` (used by another include); `Facts`, `Choice`, `choose`, `marker_state`, `placement`, `library_base` gated with `#[cfg(test)]` (only the in-file tests use them).

## Notes

- The shared, path-included modules (`compatibility`, `machine-state`) are used by other crates, so dead items there were suppressed or gated rather than deleted.
- Test-target warnings (`unnecessary qualification`, unused imports in serve supervisor tests) are outside this cleanup and were left as they were.
