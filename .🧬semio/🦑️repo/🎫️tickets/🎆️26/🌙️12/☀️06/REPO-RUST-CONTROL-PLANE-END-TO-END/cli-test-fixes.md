# repo-cli lib test fixes

`cargo test -p semio-framework-repo-cli --lib`: 137 passed, 0 failed, 4 ignored.

| Test | Cause | Fix |
| --- | --- | --- |
| atomic_write exact_replacement_and_cancellation | `SEMIO_TEST_ARTIFACT_DIR` unwrapped; unset outside `repo test` | fall back to `temp_dir` (repo convention) |
| disk_admission_physical_scope | `SEMIO_WORKSPACE_ROOT` and `SEMIO_TEST_ARTIFACT_DIR` required | artifact dir falls back to `temp_dir`; source root falls back to the ancestor of `CARGO_MANIFEST_DIR` holding `.🧬semio` |
| technology_documents_follow_the_shared_fixtures | same artifact-dir unwrap | `temp_dir` fallback |
| ticket_read_commands_address_the_requested_documents | same | `temp_dir` fallback |
| explicit_test_selectors_never_widen_to_workspace_scope | same | `temp_dir` fallback |
| published_root_commands_match_the_executable_tree_in_order | `root.json` order (os, semio, cpp, commit, micro-commit, agents, clean) differed from the `root()` children order after the native-verb ports | `root()` children reordered to the published order |
| diagnostics_arrive_before_the_child_finishes | spawned host `repo tools exec`, whose installed launcher is stale (1.0.0) and refuses the registry handoff (exit 2) | test spawns `python3` (`python` on windows) directly: hermetic, same stream and bound contract |
| native_version_matches_shared_report_vectors | Rust `VERSION` was 1.0.0; Go core, `minimumLauncher` and the version-contract fixture are 1.1.0 | `VERSION` = 1.1.0 |
| managed_and_detached_links_match_launcher_vectors | shared `managed.json` gained `neutral*` mutations the Rust test never built, so they fell through as plain managed | test now builds neutral consumer bindings, the consumer record (id, suffix and directory read from the consumer schema), a linked store (canonical path) and the wrong/target/duplicate variants |

Note: the installed `repo` launcher on PATH reports 1.0.0 and needs reinstalling to 1.1.0 (host state, not changed).
