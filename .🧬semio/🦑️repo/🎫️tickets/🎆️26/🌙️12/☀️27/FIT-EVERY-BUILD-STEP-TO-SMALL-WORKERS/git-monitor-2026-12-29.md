# 🧯️ Our git calls no longer wait for git's file system monitor (29 December 2026)

Stage `our-git-never-waits-for-the-monitor-stage`.

## Why

macOS loses file events on the hub without a notice. git's monitor waits for the event of its own marker file, so a git command that asks it can take minutes or never end.

## The definition

`gitMonitorArgsV1()` in `🧰️framework/🔨️modules/🏃️process/🧰️tools/🌿️git/🟦️.ts`: the shared git interface of the process tools existed already (`gitOutputSyncV1`, `gitSyncV1`, `gitV1`), so it was extended instead of building another one. The three functions put the arguments in front themselves; every direct spawn in the library spreads `...gitMonitorArgsV1()`. It is a function, not a constant, so that a fact of the machine can decide there later. That decision is not built.

The injection was not put into the generic tool runner (`runToolV1`): it would also change `config` questions and the calls of the replica, and most library spawns that the runner never sees would still need the definition.

## Which commands ask (git 2.54.0, macOS, seen with GIT_TRACE_FSMONITOR, line `refresh fsmonitor`)

- Ask: `status`, `diff` (worktree, `--cached`, `HEAD`), `ls-files` in every form used, `grep -l`, `rev-parse --verify :path`, `check-ignore` without `--no-index`, `add`, `rm`, `commit`, `reset`.
- Do not ask: `diff A..B`, `grep --untracked`, `grep <commit>`, `log`, `rev-parse` of a ref or path name, `cat-file`, `check-ignore --no-index`, `config`, `merge-base`, `rev-list`, `tag`, `branch`, `show`, `ls-tree`, `archive`, `hash-object`, `for-each-ref`.

The list is `🧰️tools/🧪️tests/🧫️fixtures/🌿️git-monitor.json`; the test asks git for every row.

A call with `core.fsmonitor=false` in a checkout whose index still carries the monitor extension traces `remove fsmonitor`. That is no question to the monitor; a test that takes "the trace is not empty" as "asked" is wrong.

The test preload `🧪️testing/🟨️bun/🧹️scratch/📜️script.ts` pins `core.fsmonitor=false` for every test process through `GIT_CONFIG_COUNT`; the test removes all `GIT_*` variables for its own calls.

## Left as they are

- `🤝️shared-worktree`, `🌿️git`, `📸️snapshot`, the monitor's own commands.
- Calls that do not ask: `diff base..head` (commit metrics), `grep --untracked` (styling source), `log` (held puts), `config`, `check-ignore --no-index`, `cat-file`, `rev-parse` of names.
- Outside the library: the census scripts in `🔨️modules/🧪️test/🎯️acceptance` (unpinned `ls-files`, `grep`) and the developer commands of `💻️client` (`git diff`, `git blame` asked for by a person).
- Rust: the four unpinned places got the literal argument. Not compiled. There is no shared Rust definition; the law asks a Rust file that calls git to carry the same string as the TypeScript definition (coarse: per file).

## Law

`🧰️tools/🧪️tests/🌿️git/🟦️.ts`: scans the process module and the library; a call of `"git"` passes with the shared arguments or with a literal subcommand that never reads the index. Exceptions with their reasons and call counts are in the fixture. Red on live: 55 calls in 43 files beyond the exceptions.

## Places changed

TypeScript: the three functions of the git interface; `ls-files`, `diff`, `grep`, `rev-parse :path`, `rm` and general git runners in the path envelope budget, incremental command, test-file (embedding crates, checkout condition), registry consistency, stage clone, selection, cache-gc runner, preflight graph laws, parity collect, Bazel script, seal membership, bootstrap admission, verify commands, schema document projection, commit (`ls-files`, `diff --cached`, the general runner, staged numstat), slice lab, authoring (unmirror, sandbox, command), discovery, normalization capture and admission, workspace cleanup, Cargo membership, testkit leaks and five laws. Scheduler and graph-state tree lost their typed pins (the interface adds them). Rust, one literal each, not compiled: code style `git status`, workspace cleanup `ls-files`, the commit git port, the unit plan's inventory.

## Measured on the hub (`git-monitor-measure.json`, load 62 to 79)

Inconclusive: most calls with and without the monitor were ended at 60 s. Completed ones: `ls-files -z` 13.3 s with, 11.8 s and 6.2 s without; `diff --name-only HEAD` over 60 s with, 35.5 s without; `grep -l` 52.1 s with, 46.7 s without. Run again on a quiet machine before any decision for the monitor.

## Found beside

`☀️27/FAST-LANDINGS-AND-TESTS/check-banned.py` runs `git ls-files` without the pin; on 29 December at 09:25 it hung for 4 minutes on it (seen: the git child, no processor time). Git's own `GIT_CONFIG_COUNT` pin in the environment let it through.

The law reads sources; it cannot see a subcommand that arrives in a variable, so such a spawn must carry the arguments itself.

## Checks

- Law `🧰️tools/🧪️tests/🌿️git/🟦️.ts`: 3 of 3 passed (run `20261229T063809449Z-84785-por5y8`). After it, only a docstring and one type cast changed in the test; not run again.
- Types of the stage: first run exit 1 (one new error, in the law test), second run exit 0.
- Tests ran on a linked mirror of live with the stage over it (test folders copied), bundled several files per bun process because each process waited many minutes for memory.
- One real break found and fixed: `🧭️selection/🧪️tests` evaluates `buildChangedFilesCommandsV1` with injected bindings; `gitMonitorArgsV1` is now one of them (9 of 9 passed afterwards).
- Red on the stage and on pure live (seen): package export targets, live store isolation (2), registry lock, `ignore checks preserve Git results without invoking fsmonitor`, sampled duplicate JSON keys, ticket output guard, indexed generated output.
- Red on the mirror, green on live (seen), cause inferred from the messages: checkout laws (the walk does not enter linked folders), taxonomy `scoped generator checks` (owner policy refuses symlinks).
- Red and NOT compared with live: Bazel (3), generated digest (1), units (2), declared task graph laws (1, lists task cycles of the repository), cache correctness (1, lists `semio-tech-play` targets), direct tool declarations (2, lists four paths outside this stage).
- NOT run to an end: `path-envelope/📐️budget/🧪️tests/🟦️.ts` (ended at 6 minutes), `⚖️laws/🧰️direct-tool-spawn` (never started).
- Rust: not compiled, no Rust test.

## Gate

`stage-drift.py`: 51 files, nothing moved. `landing-renews-tools.py`: exit 1, 23 files in the tools, needs a window. `restarts-services.py`: restarts `cache` (11 files).

## Stopped

29 December about 10:30, the hub out of memory: the own test runner (`run-g.sh`, waiting on the quiet file, nothing else running). The mirror `~/.local/share/semio/bounded-mirrors/our-git-never-waits-for-the-monitor-stage` stays.
