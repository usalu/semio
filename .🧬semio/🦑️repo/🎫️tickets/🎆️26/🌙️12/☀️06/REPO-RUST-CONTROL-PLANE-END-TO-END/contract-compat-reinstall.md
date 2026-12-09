# Contract compatibility classes and self-reinstall

## Design
- Policy: `build/command/admission/schema/compatibility.json` (ignored keywords, ignored text definitions `Messages` and `ArgumentDiagnostics`, opaque value keywords, additive optional properties). Reinstall policy next to it in `reinstall.json` (opt-out `SEMIO_REPO_SELF_REINSTALL=off`, re-exec marker `SEMIO_REPO_SELF_REINSTALL_ATTEMPTED`, install words `run repo-mcp:install`).
- Algorithm (`admission/compatibility/🦀️.rs`, included by path also into the launcher workspaces crate): flatten both contracts into facts; compatible iff every embedded fact still exists and every added fact lies under a newly added optional property. Required, enum, const, type, bounds, `$ref`, grammar changes and any removal are incompatible. Text, descriptions and new optional fields are compatible.
- `contract_state`: pin equal to embedded digest admits; otherwise the live file must be compatible (pin mismatch now falls back to the live file instead of a flat Stale).
- Self-reinstall (`admission/reinstall/🦀️.rs`): `decide` (pure, fake-installer tested) runs exactly one `repo run repo-mcp:install` (it joins the scheduler's `machineWideTargets` lease, no second mechanism), prints en/de start and heartbeat lines, honours cancellation (exit 130), prints the failing output tail and exits 1 on failure, re-execs the new binary once with the attempted marker (never loops). Wired into `repo cargo` (Stale or Missing) and into the Drifted namespace branch of `prepare_workspace`.
- Namespace declarations (coordinator addition): `Declaration` now embeds its source and pinned paths; when digest and exact-pin schema fail, the pinned subtrees are compared by the same policy, so text or additive edits of the 8 pinned declarations no longer drift the namespace.
- Vectors: `admission/tests/compatibility/🔣️.json` (inline bases, the real Cargo contract, and declaration projections) with the Python oracle `🐍️.py` next to it; the contract-pin vectors and oracle were updated to the new semantics.

## Results
- Python oracles: compatibility and contract-pin `ok`.
- `check -p semio-framework-repo-cli --bin repo`: passed.
- `test -p semio-framework-repo-launcher-workspaces`: 15 passed, 0 failed (includes the duplicate-key fixture, the embedded-declaration test and the real consumers-schema text-edit test: a description edit stays accepted, a changed `version.const` is rejected).
- `test -p semio-framework-repo-cli --lib`: does not compile its test target because of peer files `queries/current_plan.rs` and `queries/task_plan_reply.rs` (`task_plan_reply` missing); the admission, compatibility and reinstall tests are therefore compiled but not run. (`--bin repo` has no tests.)
- Live check: the in-memory edit of the real pinned consumers schema (launcher test) is the vector-based check; no scratch checkout was run through `repo cargo`.
- Incident: at 16:36 the compat Rust file, the vectors and the oracle were overwritten by older copies (last-writer-wins) and were restored; the duplicate-key rejection (a fixture requires it) uses a hand scanner, no new dependency.
