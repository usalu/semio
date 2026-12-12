# Add Detached Repo Runs

## Implementation

- `repo run --detach` and `repo capacity run --detach` return a run ID after a detached supervisor starts. Add `--json` to receive the handle as a JSON object.
- `repo runs list|status|wait|log|kill` uses that ID to read its machine-state record and output. `wait --json` replays and streams newline-delimited progress and exits with the run's exit code.
- The queue and graph client publish structured phases. The native build driver, Cargo, and Bazel contribute compiler progress. A missing count or total is null. Commands emit the phases they actually enter.
- Cancellation requires the owning agent and session, or explicit `--force`. The CLI drops a request in the run's private machine-state directory. The supervisor stops only the command tree it started. Detached invocations receive distinct scheduler job keys so cancellation does not stop a coalesced build submitted by another agent.
- The JSON contract and language-neutral fixtures live under `🪂️runs`. The tests check the record with both the repository validator and Ajv, exercise the CLI lifecycle, and verify help in English and German.

## Verification on December 9, 2026

| Check | Result |
| --- | --- |
| Detached run, build door, and operations tests | 38 passed, 0 failed. Run `20261209T131841527Z-35487-30kym2`. |
| Scoped `repo typecheck --local --no-importers` | 11 touched TypeScript files, 0 errors. Run `20261209T131841509Z-35490-xz7ori`. |
| Importer-inclusive `repo typecheck --local` | 11 touched files and 56 importers. Two errors in existing importers. Run `20261209T131712244Z-34766-dxe9sb`. |
| Live capacity run, wait, and owner cancellation | Run `20261209T131116850Z-26642-84kde0` emitted queue and running events, then a compiler-format test line produced JSON with `completed: 19` and `total: 24`. A second agent's kill was refused in German with exit 2. The owning session cancelled without force and the waiting CLI returned 143. The raw output remained available through `runs log`. |
| Live task graph and cancellation | Run `20261209T131116843Z-26643-2cquuy` reported `queue` and `graph-read` events with the graph service's `start`, `load`, `plan`, and `slice` details. The owning session cancelled the dry run while the graph was still reading. Wait returned 143. |

The importer-inclusive typecheck reported an IPC payload typed as `unknown` in the graph host's overlay test and a missing `signal` argument in the read-only status call at the build entry point. The final typechecks bypassed the unrelated fleet edit-health wait and used the live source. Live execution used the macOS launcher. The full Rust binary, native Windows, and Linux were unavailable for execution here.

The configured repo MCP server closed during initialization. The installed `repo` is the launcher and reports that it cannot serve MCP without the full native command. The `repo://goals` resource and ticket registration and closure were unavailable. The matching goal in the checkout is `AI-OPTIMIZED-REPO/REPO-CLIENT/REPO-BINARY/REPO-CLI`. This report is saved in the requested new ticket directory.

The feature touches the build operation catalogue, validation schema and help fixtures, command routing, native single-task argument dispatch, the capacity command, and graph planning and scheduler invocation. The detached run implementation, worker, JSON schema, and contract tests are in `🪂️runs`.
