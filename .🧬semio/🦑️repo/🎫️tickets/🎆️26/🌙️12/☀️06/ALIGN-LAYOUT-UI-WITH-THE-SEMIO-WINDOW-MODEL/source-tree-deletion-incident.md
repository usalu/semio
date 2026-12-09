# Incident: tracked source files deleted from the shared worktree (2026-12-08, 08:05 to 08:19 CET)

Status: files restored; culprit NOT proven; no tooling change made.

## 1. What was missing and what was restored

`git ls-files -d` at 08:26 listed 34,180 files; at 08:38 33,575 (someone else restored part of cad meanwhile). Two reads one minute apart (08:38 and 08:39) were identical, and a per-area snapshot taken twice a minute apart was identical (33,570 files in 53 areas, excluding the three junk or ephemeral paths below), so nobody else was restoring.

| Area (git paths) | Missing before |
|---|---|
| plugins/stdio (artifacts 26,671, registry 190, oracles 31, tests 24) | 26,916 |
| plugins/remodel | 1,741 |
| plugins/cad | 1,078 |
| plugins/note | 871 |
| mit-bestand/bericht (zwischenbericht 773, forschungsbericht 696, rest) | about 1,490 |
| plugins/raster, imperative, dag, trinity | 375, 358, 308, 63 |
| modules/fem engine, spatial-kernel engine | 194, 61 |
| framework/products/repo modules, framework process testing, os modules | 78, 27, 14 |
| other (bridges, packages, commands, AGENTS.md, README.md, tests) | about 100 |

Restore command: `python3 -I .../scratchpad/restore.py . <area prefixes>` (writes only missing files from the index, never overwrites).

Result: `missing 33570`, `restored 33570`. Afterwards `git ls-files -d` lists 5 files, left alone on purpose:

- `--print/seen.json` and `-vV/seen.json`: already shown as deleted in the session's initial git status, so deleted before the incident (junk directories named like command-line flags).
- 3 ephemeral queue files under `FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/scripts` (H403/inflight, RF7/queue.sim).

Edits made after the index snapshot to any of the restored files are not recoverable from the index (see the 08:40 update in `status-and-velocity.md`).

## 2. Timeline reconstructed from evidence

Directory mtimes are a trap here: directories of areas somebody already restored (block, space, dev, root files) carry the restore time, not the deletion time. Only areas that were still empty keep their deletion time.

- 08:03 to 08:06: about 3,000 execs per minute of the native `repo` binary (macOS unified log, AppleSystemPolicy lines), ending at 08:06:16.
- 08:05:20: machine g1-m02 published eight edits through the replica (native-build storage cleanup command, process leases, repo-cache-reset `reset`, cache store opening, bootstrap tools, build host and utility commands). Found in `.cache/f/state.wal`.
- 08:05:28/29: plugins/cad emptied (earliest deletion mtime). 08:06:12 to 08:06:15: imperative, remodel, trinity, dag, raster, stdio, spatial-kernel and fem engine. 08:06:51 to 08:07:03: mit-bestand. 08:07:03 to 08:07:58: trinity and norm artifacts (about 24,000 directories touched in one minute).
- 08:07:32: 22 files of remodel/tests rewritten in one second while 3 sibling files stayed missing (unexplained).
- 08:05:42 to 08:05:51: readiness stages `repo-mcp` and `native` failed (`global.json` missing, "Workspace root requires paired package.json workspaces and project.json" at 08:13).
- 08:13:41: `repo test-file` failed on a missing `tsconfig.json` at the root; 08:14:29 to 08:15:04 root files and tests restored by another actor.
- 08:11:20: the replica daemon (pid 20382) restarted.
- 08:21:47 onward: warden `repo cache gc --reclaim=...` runs (host free space 11.3 to 12.4 GiB, below the 13.5 GiB hard mark). Their log (`disk-watermark.reclaim.log`) starts at 08:21 and is overwritten per run.

Deleted files left their directories in place (cad has 0 files but all its directories), so the deleter unlinked files one by one and did not prune. That excludes the replica apply path, which prunes emptied directories.

## 3. Culprit: not established

Nothing in the surviving logs records the deletion. The warden's gc runs on record all start at 08:21 or later, after the deletion window, and the earlier run logs are gone. The honest conclusion is therefore: the deleter is unknown.

Ruled out by reading the code (each is bounded to the cache or store roots, not to the worktree):

- CAS adopt/collector/reclaim: the adopt places are only `.cache/b/...` and the Bazel cache; reclaim unlinks store objects only.
- Test-artifact retention (`retainRepositoryTestArtifactsV1`): confined to the diagnostics store `tests` directory with receipts.
- Stale target collector (`collectStaleTargetsV1`): only `.ticket-*` directories that carry Cargo markers.
- Compiler temporaries collector: lane `temporaries` directories only.
- Shared-worktree staging-trees, compaction and journal sweeps: store root only. Its `adopt-journal.jsonl` is stale (Dec 4).
- `repo clean` (workspace-cleanup): ticket output removal has tracked-file guards; no evidence it ran.
- The scratchpad `prune.py` (cargo build-dir pruning) only touches `rl-b/debug/build`.

One design weakness found on the way, not proven to have been involved: `removeCargoGcTreeV1` (`.../gc/📏️tree/🟦️.ts`) is the single removal choke point of the cargo gc collectors and runs `rm(path,{recursive:true,force:true})` on whatever path it is given, with no containment or tracked-file check.

## 4. Strongest open leads

1. The half-applied edit set of g1-m02 (08:05:20) to the cleanup command, leases, `reset`, store opening and bootstrap tools, applied live by the replica while the `repo` exec storm was running. Diff those files against HEAD for any code that resolves a root to the worktree.
2. The replica daemon (restarted 08:11:20) and peer g1-m06, which published about 35,000 events at 08:10 to 08:11 (restore-like puts).
3. The 08:07:32 partial rewrite of remodel/tests.

## 5. Fix status

The cause is still unproven, so the change below is defence in depth and is not claimed to fix the incident.

## 6. Defence-in-depth guard (added after the incident)

Change: `removeCargoGcTreeV1(path,control,root)` now takes a required containment root and calls `cargoGcRefusalV1` before any removal; a refusal throws a bilingual (EN / DE) error and removes nothing. The decision fails closed:

- The parent of the path and the root are resolved through realpath (NFC-normalised). A link at the path is removed as a link and never followed.
- `outside`: the target is not strictly inside the root. `root`: the target is the root. `unverifiable`: relative paths or an unresolvable root or parent.
- Worktree rule: if a `.git` exists in any ancestor, the target must also lie under a declared cache directory (`.cache` or `.🧬semio/🦑️repo/⚡️cache`), otherwise `worktree`. This is the cheaper rule the coordinator allowed; no `git ls-files` call per removal, because the index is about 90 MB.
- Policy and the EN/DE texts live in `🧹️gc/📏️tree/🧬️schema/🔣️.json`.

Callers now passing a root: units, incremental, targets and runs collectors (the store), lane-units (`dirname(root)`). The same check (`assertCargoGcRemovalV1` / `cargoGcRefusalV1`) was added to the other unguarded removals: `removeLaneV1` (lane base and incremental directories), `removeCacheRootV1` (against its parent), the supersession `rmSync` of unit entries, and `collectCacheV1` in the cache-gc runner (reported as a failed removal with `error.refused`, in addition to its existing `insideBase` check).

Behaviour note: a refusal in the cargo collectors aborts that collection loudly instead of skipping the one candidate.

Tests: `🧹️gc/📏️tree/🧪️tests/🟦️.ts` replays the language-agnostic fixture `🧹️gc/📏️tree/🧪️tests/🧫️fixtures/🔣️.json` (tracked file and directory refused, outside path, root, parent traversal, link escape, missing root refused; cache dir in a plain store and under `.cache` in a worktree removed; link removed as a link; missing path accepted), plus a remove-port test and EN/DE message checks.

Test result (run through `repo test-file`, local): the new guard suite passes (13 tests). The gc and lane suites also pass (targets, incremental, runs, units, lane-units, temporaries, auto-reclaim, headroom, schedule, ballast, compilers, holder, gc, lane): 17 of 18 files. One file fails: `🧹️gc/🪢️supersession/🧪️tests/🟦️.ts`, test "a hit on a key refreshes its stored time", at `lookupUnitV1(...)?.key` returning undefined (line 120). That line is a store lookup and calls no removal, so it does not run the new guard; I did not establish whether it also failed before this change (no git writes allowed, so no stash comparison). It needs a separate check. The `cache-gc` runner tests were not run.
