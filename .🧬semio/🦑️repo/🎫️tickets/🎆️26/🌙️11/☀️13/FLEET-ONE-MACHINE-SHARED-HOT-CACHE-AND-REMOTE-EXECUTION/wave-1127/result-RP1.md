ready to land: /Users/ueli/semio-wave-sp/1203/RP1/stage

# RP1: landed fixes never reach workers

Depends on U1c and FR1 (the fleet-status command file is stacked on the FR1 stage version).

## Per-cause counts (15 workers, read-only evidence from the server store)

| Cause | Workers |
|---|---|
| code skew only, honestly lagging but judged diverged | 7 |
| stale-reference tree diff artifact (g1-server view about 11 min older) | 13 of 13 live |
| apply backlog | 1 (m05) |
| dead daemon | 1 (m11, 8.5 h silent, 37,241 events behind) |
| daemon never ran | 1 (m09) |
| dropped events, non-idempotent apply, disk/inode on the replica | 0 |
| excluded paths, case or emoji normalization as verdict driver | 0 (warnings only) |

Landed files do reach 12 of 15 workers; the verdict, not the replica, was wrong for most of them.

## What the stage changes

1. Honest verdict: a worker whose only differing field is `code` is `lagging` (names the code); refused or fallback code, or any other field, stays `diverged` (`🩺️attest`, vectors in `🧫️fixtures/🦎️code-skew.json`, Python oracle agrees on 112 vectors).
2. Convergence by construction: `🩺️attest/🌲️digest-tree` (256 leaves, 16 nodes, root, sha256; 1+16+16 digests per differing node) and `auditReplicaV1`/`repairPathsV1` in `🔁️replica`: periodic path-scoped repair against the store fold, no peer or verdict needed, `touched` exclusion for events after the cursors, escalation to `repairV1`. Option `auditMilliseconds` (default 1 h, jittered).
3. Read-only `repo fleet replica <worker> [<path>] [--json]` (`🔁️replica/🔭️replica-view`, catalog, bilingual en/de, help snapshot regenerated: rows root, fleet, fleet replica; the new example also appears under fleet broken, schedule and run because they have no own example).
4. README section in `🤝️shared-worktree`.

## Proof (overlay `boot-RP1`, nice 10)

- bun tests: digest-tree, attest (161), code-skew, replica-view (256 with code-skew), operations help (278 with the two above), replica audit integration test `🔁️replica/🧪️tests/🔬️audit.ts` (clean replica finds 0 drift, dropped register is repaired without a peer; it caught a real argument bug in `auditReplicaV1`, fixed).
- Independent Python oracles: digest-tree 13 vectors 0 mismatches, attest 112 vectors 0 mismatches, replica-view 0 mismatches.
- Stage-restricted `tsc`: no error in any staged file (remaining errors are pre-existing in unrelated files).
- No symlinks in the stage.

## Operator actions the code cannot fix

- m05: foreign memory about 39 GB under wininit.exe, free disk, let the replica catch up.
- m09: start the daemon or `repo retire` it.
- m11: restart the sidecar launchers (daemon dead 8.5 h).
- m14: power, sleep, network.
- m02: quit the ChatGPT app, drain swap. m04: drain swap, free inodes.
- `repo fleet hostname apply` on m03, m06, m15, m16.
- Workers still running pre-fix code (self-check refusals) need one restart into the landed code; no restart-based fix is claimed.

## Not done

- No live fleet run: remote workers were only read; the audit becomes active once a worker runs the landed code.
- Cargo-style full-repo typecheck not run, only staged files.
