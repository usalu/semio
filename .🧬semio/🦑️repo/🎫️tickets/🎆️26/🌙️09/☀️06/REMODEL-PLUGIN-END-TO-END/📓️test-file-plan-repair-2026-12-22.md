# Test-file plan repair, 2026-12-22

## Cause
The uncommitted refactor of `🏗️build/🔬️test-file` changed the callers only: Go module selection now asks for manifest presence instead of reading `go.mod`, and the single-package Cargo selector shares the workspace evidence cache so each manifest is read and parsed once.

## Design
- `workspace::manifest_path_limit()` is the `EvidenceBounds.manifests` bound of the workspace schema. It bounds the Go presence cache too.
- `Evidence::manifest_observation` caches the parsed manifest with the facts that needed the raw text: whether `[package] name`, `[[test]] name` and `[[test]] path` are plain quoted spellings. The source text is not retained.
- `Workspace::observe_optional_file_facts` (filesystem workspace) reports a bounded regular file without reading it: absent is `None`; a directory, a link or an oversized file is refused. Vectors: `optionalFacts` in `📝️workspace/🧪️tests/physical-read.json`, run by the Rust and TypeScript tests.
- The Go execution owner uses the same `GoManifestObservations` selector as the planner; `runner::go` is gone.

## Later breaks found by the same check

- `fleet-status-reader-context`: the status projection passes `SwapBaseline::from_record(&prior)` to the sampler, as the gate selection and the TypeScript twin do.
- `library-build-unit-exec`: `dotnet::validate_configuration` now exists and is what `execute` uses; csproj/props/targets that widen the graph are refused (shared vectors in Rust and TypeScript).
- `repo-dashboard-terminal-core` (19 errors): the sessions view had landed without its targets. Added the bilingual labels, `ReadyRequest.incarnation`, `Dashboard.agent_jobs_age_check`, `SessionInfo.run_id` and the run lookups.

## Run lookups (chosen design; the original intent is not recorded anywhere in the repo)

A task running a Repo command opens a run record under its own pid. The dashboard asks `run_record::run_of_process(root, pid, started_ms)` off the interface thread: first record of that pid that does not start more than `ownerToleranceMilliseconds` before the process. Bounded to six attempts with doubling patience per task incarnation. The id is kept across daemon updates of the same process and read with `Dashboard::selected_run_id`. It is not rendered anywhere yet.

The operations catalog declares `run-record show` with the handler `run_record_command::try_run`, which no Rust source defines.

## CLI repairs
- Early task plan: an explicit `run --dry-run` not claimed by a build request is planned before the fleet mesh is ensured; the mesh is ensured later only when the runtime actually serves.
- `units exec` receives the words after the `[build] units` prefix.
- The host-capacity command reports through a `Diagnostic` writer supplied by its runtime.
- `run-record show <id> [--json]` has a handler (exit 0 receipt, 1 missing, 2 usage) over the run-record crate. The MCP surface exclusion made before the handler existed was left in place.
- Missing test data was written: parking `publication.json` and `observation.json`, stoppable-group counts, cargo session release phases. Entry point fixtures now list `run-record`.
- A repeated `--level` is refused as `option.repeated`, as the shared vectors declare.

## Stale launcher seed (`~/.local/share/semio/launcher/bin/repo`)
With `SEMIO_MACHINE_STATE_DIRECTORY` set, the native `repo` does not serve a script itself and hands over to the retained launcher. That launcher dated from Dec 6, built for an older registry pin, so it refused the handoff. Its identity line (`repo launcher seed (contract 1)`) predates the marker `, seed, runtime ` that the installer requires, so the hinted rebuild refused to replace it ("Owned bootstrap executable required"). The file was renamed to `repo.stale-2026-12-06` and the rebuild then succeeded.

## Stale data found by the tests
- `🏃️process/🧰️tools/🗜️runtime/🔣️.json` lagged the tool registry (changed Dec 20), so the native planner declined every table suite that does not declare Python. Rewritten with its generator `🟦️.ts`.
- Open: `🔒️leases/📁️physical/🧪️tests/🔐️descriptors/🐍️oracle/🐍️.py` has no `__main__` entry point and no oracle above it, so an affected plan of that folder is refused (`oracle.orphan`, also from the installed CLI). `🎯️affected/🧪️tests/nested-suite.json` expects one planned file and two members there. Adding an entry point gives two planned files, so the script is unchanged; the oracle has to be owned by its case, or the fixture changed. This is the one failing test of the test-file-plan crate.

## State at hand-over (14:15)
- Open: `🚦️ready/🩺️workers/🦀️.rs` (written 05:52, after the successful install of 05:40) imports `super::readiness::unanswered` and `super::store::read_parallel_within`, which no file defines. `repo-dashboard-fleet` does not compile, so `repo-cli` and the next install fail until its author lands them.
- Not rerun after the last edits: `repo-cli` tests (blocked by the above), `filesystem-workspace` tests with `SEMIO_TEST_ARTIFACT_DIR` set, the resident status test, host-capacity tests.
