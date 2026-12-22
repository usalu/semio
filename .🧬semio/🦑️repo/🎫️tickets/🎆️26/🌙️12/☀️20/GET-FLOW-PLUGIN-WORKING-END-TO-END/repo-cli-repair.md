# 🩹 Repo CLI Repair (2026-12-22)

Symptom: every `repo cargo` and `repo test-rust` was refused with `[stale-binary-contract]`, and `repo run repo-mcp:install` did not compile.

Paths: `R` = `🧰️framework/🛍️products/🦑️repo/🔨️modules`, `TF` = `R/📚️library/🏗️build/🔬️test-file`, `H` = `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity`.

## ❌ Errors and fixes

| # | Error | Cause | Fix |
|---|---|---|---|
| 1 | `workspace::manifest_path_limit` missing (`TF/🧭️runner/🦀️.rs`) | Half-synced peer change | Arrived by replica sync (03:26), not edited by me |
| 2 | `Evidence::manifest_observation` missing | Same | Arrived by replica sync (03:26) |
| 3 | `runner::go` removed, `TF/🏃️run/🐹️go/🦀️.rs` still called it | Same | Arrived by replica sync (03:26) |
| 4 | `Workspace::observe_optional_file_facts` missing | Same | Arrived by replica sync (03:26) |
| 5 | `sampling::sample` given `&Value`, wants `SwapBaseline` (`H/🎫️gate/📖️status/🦀️.rs`) | Caller not migrated | Edited: `SwapBaseline::from_record(&prior)`, as `🎫️gate/🚪️selection` does |
| 6 | Help build script panic `documented operation flag` | `cache gc` lists `--within`, the catalogue had no definition | Added the flag (en, de) to `R/📚️library/🏗️build/⚙️operations/📖️help/🗜️runtime/🔣️.json` |
| 7 | Unresolved module `run_lookups` | Peer landed the declaration (03:46) before the folder (04:06) | See below |
| 8 | E0308 in `R/🎛️dashboard/🖥️terminal/🦀️.rs`: `poll_daemon` wants a `Connection` | Caller not migrated (present since commit 775 state of the file) | Edited: pass `lifecycle::connect_or_start` |

No missing definition was restored from captures or git history: errors 1–4 were already repaired in the live tree when the search for them ran.

## ⚠️ For the peer working on run lookups

While `🔎️run-lookups` was absent I removed your wiring from `📡️sessions/🦀️.rs` (`mod`, `use`, the `poll_run_lookups` call) and `🪟️windows/🦀️.rs` (field, initializer) to get a build. That was the wrong workaround.

| Time | Event |
|---|---|
| 04:00 | Wiring removed by me |
| 04:06 | `🔎️run-lookups` arrived |
| 04:09 | Wiring put back by me |
| 04:10:15 | Both files rewritten without it; no edit of mine (likely replica sync writing back a version made from my removal, not proven) |
| 04:22:06 | Wiring put back again |
| 04:24, 04:27, 04:36, 04:38, 04:42 | Still present |

Please check that your own copy of both files has it. `semio-framework-repo-dashboard-terminal` compiled with the wiring in the last install run.

## 🧪️ Related test edit

`H/🧪️tests/📡️sampling/🦀️.rs` still passed `&Value` to `sample` and `reduce`; it now passes `SwapBaseline`.

## 🚧️ Routes that did not work

- `repo run repo-mcp:install --source=snapshot` is refused: `Release publication requires the held original checkout`.
- One install run by the machine's `ready` pipeline and one of mine failed only because source promotion did not finish within its wait.

## 📦️ Result

Not installed. The installed binary is still generation `2ad85c22…` of 2026-12-19, so `repo cargo` and `repo test-rust` are still refused and the text extension check has not run. Nothing was tested by running: the sampling test edit is unverified.

The last install run (`.cache/f/runs/20261222T032231282Z-88228-mrmq5f`) passed `dashboard-terminal` and stopped in `semio-framework-repo-cli` with 16 errors.

`🅿️parking/🦀️.rs` synced at 04:36:36, after that run captured its source; it defines `Occupancy`, `ObservationFailure`, `PublicationFailed`, `ObservationFailed` and the `Ports` methods, so those errors are probably gone (not rebuilt).

Still defined nowhere at 04:42 (searched the live tree, HEAD, HEAD~1, HEAD~3 and the captures and snapshot lanes under `~/.l/3f08`), while the callers dated 2026-12-20/21 are present:

- `run_record_command::try_run` (module of `repo-cli`, referenced by the generated verb table)
- `repo_cli::heal_installation`
- `namespace::exact_file`
- `build_queries::current_plan::{ReadOnlyPlan, before_mesh_candidate}`
- `capacity_observation::{Diagnostic, Runtime::diagnostic}` and `write_terminal_diagnostic_raw`
- `reinstall::is_install` is private but called from outside its module
- `exec::arguments` takes two arguments, `🧩️units/⌨️command/🚏️plan/🏃️exec` passes one

I did not write these: they are other people's features whose files have not reached this machine, or were lost on the way. Whoever owns them needs to re-save those files on their machine, or say that they should be implemented here.
