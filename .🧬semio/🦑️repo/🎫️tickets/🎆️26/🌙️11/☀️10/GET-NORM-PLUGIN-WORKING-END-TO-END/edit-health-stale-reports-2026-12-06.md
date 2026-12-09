# Edit Health Gate: Stale Reports, Scope, Timeout Outcome (2026-12-06)

Paths relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules`. Earlier report: `edit-health-scoped-gate-2026-12-04.md`.

## Findings

The scoped gate of 2026-12-04 was not regressed. Three separate defects remained.

1. **Reports were not bound to bytes.** A lane record lists failing files only by name. A peer waited for any such file for up to 180 s (`staleMilliseconds`) after the last report, even when the file had been fixed and replicated meanwhile. Both files named in the log transpile cleanly now.
2. **Over-broad TypeScript reach for cargo.** For `cargo -p ...` the proof gave the TypeScript lane the crate directories, and the rule "a file directly in a folder above a reached folder" then matched the root `📜️script.ts` (root is above every crate). One reachable file keeps the whole lane, and the wait line printed every file of the lane, so the sealed `🧪️tests/🟦️.ts` looked gating too. Measured: with the old scope the tests file alone was dropped, `📜️script.ts` alone was kept. Cargo never reads TypeScript above its crates, and the tool runs from the sealed pin.
3. **Cancellation printed as 130.** A wait that ended `cancelled` always became exit 130, also when the capacity admission cancelled it (the wait runs inside the admission and follows its signal). A wait that reaches its limit already goes on ("starting anyway") and was not the problem.

Caveat: `run-framework.2.log` ends mid-wait with no "starting anyway" line, and `runner.log` records a runner stopped by another process at 16:52. So the exact trigger of 130 in that log is either a real signal or an admission cancel; the code now tells them apart and no longer mislabels the second.

## Changes

- Schema `🤝️shared-worktree/🔁️replica/🚒️edit-health/🧬️schema/🔣️.json`: `Digests` (path to SHA-256, max 20), optional `digests` on `Lane` and `Outcome`, `Reach.above` (boolean), `Policy.cancelledExitCode` (75), message `wait.cancelled` (en/de), `Staleness` fixture type, `Fixture.stalenesses`.
- `🤝️shared-worktree/🔁️replica/🚒️edit-health/🟦️.ts`: new port `digest`; each broken report is bound to the SHA-256 of the files' bytes (taken after the check, only for the listed files, sorted); `editHealthDigestsV1`; record parser validates digests.
- `…/🔌️adapters/🟦️.ts`: real `digest` port.
- `…/⏳️wait/🟦️.ts`: `editHealthWithoutStaleV1` runs on every poll before the scope filter. A file is dropped when the local bytes differ from the reported digest, when the file is missing here but was reported, or when it was present but never bound. It stays when absent in both (a deleted file breaks importers), when its path cannot be normalized, and for an empty or capped list (may be truncated). A lane without files is dropped. No mtime rule: with a hash an older mtime is no evidence, and a replicated file has a fresh mtime with equal bytes. A kept lane now names only the files that matter. `above:false` disables the "folder above" rule.
- `📚️library/🏗️build/📸️snapshot/🧊️frozen/📋️used/🟦️.ts`: the cargo proof sets `above:false` on the TypeScript lane only; the Rust lane keeps config above the crates.
- `📚️library/🏗️build/📸️snapshot/🚪️door/🟦️.ts`: a wait cancelled by the admission (not by SIGINT/SIGTERM of the process) prints a bilingual, actionable line (names `SEMIO_EDIT_HEALTH=off`) and exits 75; a real interrupt stays 130. A wait that gives up proceeds (unchanged, now tested).
- Fixture `🧪️tests/🧫️fixtures/🔣️.json`: 9 staleness cases, 4 new relevance cases, 4 cargo resolutions with `above:false`. Python oracle `🧪️tests/🐍️.py` implements staleness (hashlib), `above`, and the offline `-p` lock update that another machine had added to the TypeScript side without the oracle (2 mismatches before, 0 now).
- Tests: `🧪️tests/🟦️.ts` (digest fixture cases with Bun's SHA-256 as third party, adapter digests, checker binds digests, wait ignores a changed file but waits on matching bytes and gives up with the bilingual line, cargo proof ignores the sealed door and tool tests and narrows the named files); door tests in `📚️library/🏗️build/📸️snapshot/🧪️tests/🟦️.ts` (admission cancel gives 75 with en/de text, interrupt gives 130, gave-up captures).

## Verification

- `bun test` edit-health tests: 42 pass, 0 fail. Python oracle: 30 relevances, 34 resolutions, 9 stalenesses, 0 mismatches.
- `bun test` snapshot tests: 44 pass, 0 fail. (Do not `process.emit("SIGINT")` in tests: the repo's scratch cleanup listens and deletes the process scratch directory; the test calls the door's own listener.)
- Promoted with `SEMIO_REPO_SEAL=promote repo --help`: sealed snapshot 0b8178eeac61.
- Against the real tree, the cargo scope of the logged command now drops both files (`📜️script.ts` and the sealed tests file).

## Residual

- The wait still runs inside the capacity admission (an existing test pins that order so the snapshot sees the latest tree). A wait of up to 120 s holds the reservation; the new exit 75 makes a cancel there visible.
- Records from machines on older code carry no digests: their reports are dropped here for files that exist locally. Every machine needs the new code to bind reports. A digest taken after the check can in a rare race bind bytes edited during the check; the next check and heartbeat correct it.
- An unproven command (workspace-wide cargo, no `-p`) still waits for every broken lane, TypeScript included.
