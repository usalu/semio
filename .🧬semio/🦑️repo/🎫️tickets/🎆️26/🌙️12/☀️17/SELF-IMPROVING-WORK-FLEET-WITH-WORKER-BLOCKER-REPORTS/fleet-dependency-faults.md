# Fleet dependency faults in the native readiness stage

Status at time of writing: analysis complete, lock regeneration queued (see Fault 1), no source file edited.

## Fault 1: lock file of scope `.` out of date (g1-m07, g1-m18)

Evidence (`ready-log-native-failed.txt` of g1-m18): the root manifest declares devDependencies `axe-core 4.14.1` and `stylelint 18.2.0`, and `bun.lock` lacks both (`grep -c` finds 0 hits in `bun.lock`).

Why it drifted:
- `git log -S` shows `stylelint 18.2.0` entered `package.json` in commit 2dab52f8517 (Dec 9) and `axe-core 4.14.1` in c7d39e7de94 (Dec 4).
- `bun.lock` was last committed in 508f457ff1e (Nov 22); its file time is Dec 8. No manifest edit since then regenerated it.
- The only guard is `requireStagedJavascriptLocksInSyncV1` (`lock-sync`), which runs inside the dependency storage producer on the worker. It fires after the build already waited in the queue, once per worker and per retry (blockers g1-m18-94, g1-m16-28, g1-m18-97, g1-m07-54, g1-m03-6, g1-m15-25 are all this fault). Nothing checks at edit, land or preflight time, so a manifest edit without a lock edit lands unnoticed.

Fix: `SEMIO_LANGUAGE=en repo dependencies lock --scope .` (the supported route; `--help` of `repo dependencies`). It was started at 06:25 and is still waiting for the lease `native-fixed-image:.cache/b/d` (shared) that process 66282 (`tools setup all`, a peer session) holds exclusively and keeps making progress on (about 2500 items). Nothing else can run the lock before that lease frees; killing the peer was not an option. When it ends, review the `bun.lock` diff (only axe-core, stylelint and their transitive packages should appear), then `repo dependencies ensure`. The workers adopt the lock through the replica.

Follow-up (not done, needs a decision): run the same lock-sync check in `repo preflight` / `repo land` so drift is refused at the author, not at 20 workers.

## Fault 2: `node_modules` link dangling on g1-m10, g1-m20

Evidence: `🧰️framework/🛍️products/🦑️repo/node_modules` points to `.cache/b/d/m/j/99ba16f5f5b150dceeab/w/125/node_modules`, which does not exist. `createRequire(...)("@iarna/toml")` in `📥️inputs/🧮️digest/📥️read` fails, so the dependencies stage and the native stage die before they can install anything (m10 has 1162 attempts).

Why the link is stale: a generation id (`j/<id>`) is the content key of manifests, lock, members, runtime, platform and link root (`javascriptDependencyContentKeyV1`). Each time manifests or the lock change, the stage publishes a new generation and repoints the links, and retention/reclamation removes the old generation. A worker that cannot run its stage (the lock fault above, or a detached image) keeps the link to a generation that is later reclaimed. Every command, including `dependencies ensure` that would repair it, then fails on its first toml read: the repair needs the thing it repairs.

Heal (already in the tree, written today 03:41 by a peer): `healDanglingDependencyStoreV1` in `🏗️build/🧷️format-stamps/🟨️.mjs`, used by `runWithStaleReexecV1` and `exitIfStaleImplementationV1`. It removes exactly the dangling link, when its target lies under a `j/<id>/...` generation and stays missing for the settle time, and restarts, so the stage publishes it afresh. Tests: `🧷️format-stamps/🧪️tests/🩹️heal` (seven cases, language-agnostic vectors `🔣️.json` checked against the Python oracle `🐍️.py`) and `🏚️dangling-store`. I read both and found no gap to close, so I added no second implementation.

Why the workers still fail: the workers run code older than that heal. Their message is the pre-heal text ("Run `repo doctor --fix --only=storage` ... it starts without this store"), and their stack frame (`reexec 140:28`) is not where the current file throws (line 82). Replica heads: g1-m10 stopped at 00:51 UTC (`head.json` hlc 1797555096), g1-m20 at 01:42 UTC, while g1-m07/g1-m18/g1-m12 are current. g1-m10 `newer-code.json` is `exhausted` ("abandoned: the daemon ended while step restart was open"). Both lag the heal (02:41 UTC), so it cannot reach them: a delivery fault, not a heal fault. The heal needs the workers to resume the replica; I could not do that from here (mesh calls to other machines were out of scope and not asked for).

## This machine

`SEMIO_LANGUAGE=en repo dependencies ensure` was started; it waits behind the same lease as the lock. `node_modules` links here point at generation `07dcfab9dc4fae8b0079`, which exists, so no dangling link. Root `node_modules` carries `@iarna/toml`; the repo product link target (`w/125`) does not, and Node resolution climbs to the root one.

## Blockers

- Fault 1 blockers stay open until the lock lands (resolve list above).
- New blockers reported: replica lag of g1-m10/g1-m20 (heal cannot reach them) and the missing edit-time lock-sync gate.

## Update: lock attempts (07:2x to 07:35)

- First `repo dependencies lock --scope .` waited about 3200 s on the shared image lease, then ended with exit 1 ("Current lock-only installer failed", `lock-current-store-source-owners`, `completedLocks: 0`, `installerMayBeUnresolved: true`). The staged `bun.lock` in the active directory (`.cache/b/d/m/j/0fbbbf73926b30e5f3bf`) still lacks axe-core and stylelint, so the installer produced no new lock. The installer's own stderr is redacted in the run log; the registry itself answers (HTTP 200). Cause not established.
- A retry waited on the dependency store held exclusively by process 30774 (since 06:30:12, a peer or an earlier `ensure`) and was cancelled by my 170 s limit.
- Result: `bun.lock` is unchanged and fault 1 is still open. No fault 1 blocker was resolved. Next step: run the lock when process 30774 has ended, and if the installer fails again, read its unredacted stderr.

## Update: coordinator regenerated `bun.lock`; g1-server-208 implemented

- The coordinator regenerated `bun.lock` with the pinned bun 1.4.2 (`install --lockfile-only`); it now has axe-core, stylelint and their transitive packages (11 hits), prettier was pruned. This supersedes my failed `repo dependencies lock` attempts.
- `repo dependencies ensure` on this machine was queued behind the dependency store (holders 30774, then 86343, an earlier `ensure` of mine). Its result is recorded at the end of this file.

### g1-server-208: lock-sync before the author lands or provisions

Design: one offline function, no installer and no network, built on the frozen comparison the worker install already uses (`frozenV1` over `checkJavascriptLockScopesV1`), so the author and the worker can never disagree.

- `🔒️lock-sync/🟦️.ts`: `javascriptStaleLockTextsV1(root, languages)` returns one bilingual refusal per stale scope. Each text names the scope, the changed dependencies and the command `repo dependencies lock --scope <scope>`. `javascriptLockInputFilesV1(root)` lists the lock and manifest files the check reads.
- `repo preflight` (`🩺️preflight/🟦️.ts`): refuses first, before the graph laws, the host observation and any tool provisioning, in the resolved language (both when none is resolved).
- `repo land` (`🚉️land/🔬️gates/🟦️.ts`): new first gate `lock-sync` over the scratch overlay, so a changeset that edits a manifest without its lock, or lands onto a stale tree, is refused. The land schema enum (`🧬️schema/🔣️.json`) names the gate. `🔁️recheck/🟦️.ts` records the lock and manifest files as the gate's inputs, so a rebase that moves one reruns it and an unrelated live edit still rechecks nothing (the first version used a wildcard input and broke the existing recheck test; fixed).
- Tests (`🔒️lock-sync/🧪️tests/🟦️.ts`): the axe-core/stylelint drift as a fixture in English, German and both; an in-sync checkout gives no text; the input file list; source-order checks that the preflight refusal precedes any provisioning and the land gate precedes `debug-lines`. I also repaired one stale assertion there (`buildOperationRequiresV1(command,selected.tool)`) that a peer's edit had broken.
- Not done: `repo preflight` is a native Rust host check; the lock check lives in its TypeScript front, so the native handler is unchanged.

### Tests and blocker

`repo test-file` passed for `🔒️lock-sync/🧪️tests`, `🚉️land/🧪️tests`, `🚉️land/🧪️tests/🌊️drift` and `🩺️preflight/🧪️tests`. g1-server-208 is resolved.

### `repo dependencies ensure` on this machine (not finished at writing time)

Process 30774 released the store, but process 86343 (my first `ensure`, started 06:23) took it at 07:11 and is still switching generations; the second `ensure` waits behind it (655 s so far, limit 21600 s). Its log is `/private/tmp/claude-501/s/799546509126/scratchpad/ensure.log` (ends with `exit <code>`). Result to be read from that file; I did not start a third copy.

### ensure, final state of this session

My first `ensure` (86343, started before the lock fix) ended and printed nothing useful. The `ensure` started after the lock fix is still queued: it has waited 12615 s for the dependency store, held since 10:41:55 by peer process 23862 (limit 21600 s). The `node_modules` links on this machine still point at generation `07dcfab9dc4fae8b0079`, so the switch to the new generation has not happened yet. Read the exit code at the end of `/private/tmp/claude-501/s/799546509126/scratchpad/ensure.log`.
