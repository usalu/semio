# Dependency store after state relocation, 2026-12-05

## Root cause (several layers, all from the move of the state to `~/Library/Caches/semio/state/3f08bbea`)
1. Provider links inside stage trees (`j/<gen>/node_modules/react -> /Users/ueli/Documents/semio/.cache/b/d/m/j/<gen>/...`) are absolute and still named the former root. `readJavascriptDependencySourceOwnerCandidatesV1` (`physicalOnce`) refused them with "Confined bounded declared provider link required".
2. Ready receipts (`bindings.json`) of five scopes bind absolute `targetDirectory` values under the former root, so the sync stopped with "Existing current Store ready semantics changed".
3. Optional graph gate/ledger (`b/g/m/optional-gate.sqlite`) records the image root; mismatch gave "Original optional gate identity required".
4. The installed Go launcher (`~/.local/bin/repo`, built Nov 24) predates the default state resolution of `workspace-root/🐹️.go`; it stat'ed `.cache/b/d/m/j` ("Unexpected error: stat ...") unless `SEMIO_MACHINE_STATE_DIRECTORY` was exported.
5. Host residue of the piecemeal move: `b/t` held a clone of `fixed.dmg` (new inode), no `m`, and an image receipt whose ancestry chain names the old tree (relocation hint exists only for whole-tree renames).

## Fix (source, self-healing)
- `💾️storage/🟦️.ts`: `relocate` in the provider walk maps a link target under a former root to the same `j/<gen>/...` path below the current root (the sync then rewrites the link); `javascriptDependencyGenerationRelocatedV1` + `discardRelocatedJavascriptDependencyGenerationV1` retire a ready generation whose receipt binds targets outside its own directory, and the sync rebuilds it (existing resume path).
- `🏗️build/📥️inputs/💾️storage/📒️ledger/🟨️.mjs`: gate and ledger re-own their root when it differs (ledger set dirty so it recounts). It is the only ledger storing a root.
- Launcher rebuilt from source with the same overlay Go build and installed atomically; no env needed (`repo capacity status` verified without `SEMIO_MACHINE_STATE_DIRECTORY`).
- Tests: `💾️storage/🧪️tests/🔭️providers/🟦️.ts` ("provider link into a former state root", fixture row `relocated` in `🔣️.json`); `🧪️tests/📒️ledger/🟦️.ts` (forged former root in gate and ledger). Not yet executed: they need the repo test harness, queued behind capacity. No Python oracle added for the new rows.

## Host repair done by hand (one-off)
- Moved `.cache/b/t/m` into the state; later set `b/t` aside as `b/t.relocated-stale-20261205` (8.5 GB, nothing deleted); `t` is recreated as a plain directory by the automatic fallback.

## Evidence
- `deps-sync-fix8.txt`: `repo dependencies sync --all` rc=0 (earlier: fix1 provider check passed; fix2 receipts rebuilt, 6 scopes current).
- `ts-process-js-*.txt`: gate test run (see final status below).

## Gate status
- `repo run @semio-tech/process-js:test` (ts-process-js-2.txt) passed the former ledger failure and reached project graph planning, then waited on host capacity (other agents) and was cancelled by SIGTERM; not completed. `repo typecheck` not run. Rerun `repo run @semio-tech/process-js:test` and the typecheck from `acceptance.sh` when the host has room (no env override needed now).
- The new unit tests (providers `relocated`, ledger root re-own) have not run either.
- Not started: `framework-os-mcp-rs:build` (other rustc processes running).
