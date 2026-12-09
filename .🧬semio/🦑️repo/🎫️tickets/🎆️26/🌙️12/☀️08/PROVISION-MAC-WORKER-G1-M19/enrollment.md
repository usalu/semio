# Mac Worker Enrollment G1 M19

Apple silicon Mac mini (`Uelis-Mac-mini`), canonical checkout `~/Documents/semio`, group `g1`, origin `g1-m19`, 2026-12-08.

## Steps

1. Installed Apple Command Line Tools and Homebrew 7.0.20 (checksum and notarization verified).
2. Ran the sealed kit's provision script for the existing checkout ([worker-setup.sh](worker-setup.sh)): plan first, then adoption. Privileged commands were typed by the operator in a terminal.
3. Joined as `g1-m19`; store mounted at `/Volumes/semio-store`; replica, compaction and store-mount services installed.
4. Replaced the unversioned launcher with 1.1.0 (the old binary stays next to it as `repo.unversioned`).
5. `repo dependencies ensure` installed the JavaScript and Python dependencies.

## Fixed in the Repository

| Problem on a New Machine | Fix |
| --- | --- |
| `mount-plan` and `worker-service` failed with "Resolved address of the store role required" | Both provision scripts pass `--addresses` on every topology call |
| Sealed capture refused `typescript`, which is only loaded lazily | A package that only lazy imports reach is admitted as `installed:<name>@absent`; the loader skips it until it is installed and reports drift on the next start. A second agent on `g1-server` rewrote the capture part concurrently; this ticket added the per-site lazy check on top |
| The eager closure reported text found in docstrings as a package | Text-derived (lenient) sites are ignored for packages |
| A static import written after an `import()` of the same package counted as lazy | The static kind wins |
| `repo dependencies ensure` asked for the dependency partition before creating it | Link repair skips while the store is not attached |
| The import gate before the project graph refused the not yet generated icons (`🤖️generated` is not replicated), so the graph that generates them could never run | The engine closure accepts a missing import below a generated-output folder (`generatedSegments` of the engine digest policy); any other missing import is still refused. The build engine reaches most of the framework through barrel imports ([engine-import-chain.mjs](engine-import-chain.mjs)) |

## Open Findings

- The installer refuses to replace a launcher it built before the seed marker existed. `g1-m06` hit the same.
- Adoption honoured a stale local `.gitignore` (`target*`), refused 742 files and exited 1; a second run finished.
- A machine with old fleet code deadlocks on newer journal events ("Closed fleet event required"); the sealed code had to be overlaid by hand ([overlay-fleet-code.sh](overlay-fleet-code.sh)).
- Delete quarantine state is loaded only when its origin publishes again, so after a daemon restart `confirm` answers "nothing to confirm" ([confirm-delete.ts](confirm-delete.ts), [quarantine_audit.py](quarantine_audit.py)).
- `replica status` takes about 60 s on this fleet (about 928,000 files), which is why `preflight` fails its replica status, file watcher and event visibility checks.
- A command that inspects attached disk images touches `~/Downloads` and raises a macOS consent dialog; the command blocks until someone answers it.
- No automatic login is configured: after a reboot the user services start only once someone logs in.
- Three tests next to the import gate fix were red in code it does not touch: the gate's typed refusal now exits 75 where its test expects 1, and the engine digest tests no longer find the `🏗️build/🔒️leases/` prefix and the spawn-only reference of `cache-gc/launch`.
- The ready runner reruns stage `repo-mcp` on every native source change, so other machines' half-landed Rust edits keep stage 5 waiting.

## Final State

The operator halted this worker before setup finished, because the machine will be shut down.

- Joined and syncing until the halt. Stages `native`, `dependencies` and `tools` had passed; stage `repo-mcp` was rebuilding again; stage `workspace` never passed, so the machine never reported `ready` and `.cache/f/native-bootstrap.done` does not exist.
- The import gate fix was confirmed here: the gate resolved all 3,650 files and the stage 5 build went on. That build was stopped before it finished.
- Fleet services and builds were stopped. The service definitions stay installed, so the worker resumes at the next login. To retire `g1-m19` for good, remove them as well.

## Quarantined Deletes

42,196 deletes from `g1-m06` were held back. 42,181 paths had newer writes, 15 stay deleted fleet-wide. The operator chose to apply.
