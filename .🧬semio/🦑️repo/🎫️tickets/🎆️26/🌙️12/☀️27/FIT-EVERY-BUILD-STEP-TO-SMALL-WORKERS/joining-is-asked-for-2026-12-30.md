# 🤝️ Joining is asked for (`repo capacity run`)

30 December 2026. Stage `joining-is-asked-for-stage`. **Its tests have not run yet.**

## Why no run was ever joined from the root

`commandFingerprintV1` walks the working directory and stops after `fingerprintEntries` (50,000 for a booking of 512 MB, 6,250 for 64 MB). Past that it answers `unbounded:<random>`, which equals nothing.

Taken once on live, at the repository root: **`unbounded`, after 39 s** (measured). So a run started at the root could never be joined. The 632 runs of 30 December waited for a random string.

A word to ask for joining therefore gains a caller something only in a **small working directory**.

## The positive example

In the hub's scratch checkout of the capacity trial (own home, store and ledger; no read of live), with the installed `repo` and the code as it is today:

| Two equal runs, one second apart | Result |
|---|---|
| at the checkout's root | both ran; the second only queued |
| in a folder with one file | the second: "Joined the identical build that is already queued or running" |

`count-joined-runs.py` on that checkout's records: `capacity run  runs 19  with fingerprint 13  joined 1`. The counter sees a joined run.

## The workers: not reachable by the mesh's read verbs

`repo fleet mesh call g1-m18 listing` on `.cache/f/runs` answers `"error": "protected"`. No other way was tried; m21 and m15 were not asked.

## Why joining was built

No page of ☀️17 or ☀️27 says why, and none tells of a case where it helped. The scheduler's own text: one run for every agent that asks for the same request.

## Callers of `capacity run`

| Caller | Same work from several places at once? |
|---|---|
| agents and people (also the MCP tool `capacity_run`) | by chance only; they do not say the word |
| the graph read of the resident service (`🕸️graph/🔭️read`) | no: one service per machine reuses its running read |
| the native ticket owner (`⌨️command/🏃️run/schedule.rs`) | is `capacity run` itself |
| `FAST-LANDINGS-AND-TESTS/bounded.py` (not ours) | no; line 106 sets `SEMIO_CAPACITY_RUN_PRIVATE`, **to be removed by its owner** |
| examples in the operations catalog and the guard's advice | texts |

**No caller in the repository needs the word.** Searched: the framework's repo and process modules and the files at the root; not the whole repository.

## The word

`SEMIO_CAPACITY_RUN_JOINABLE=on`, a variable, not a flag: an installed native program that runs `capacity run` itself refuses a flag it does not know, and ignores a variable. The command never sees it. `SEMIO_CAPACITY_RUN_PRIVATE` is gone, with its test.

## What this stage does not do

- **The native `capacity run` still joins always** (`🏃️run/schedule.rs` reads its own fingerprint). Changing it is a native input: not touched. Until the next native release the two differ wherever the installed program handles the run itself.
- A simpler end, if nobody joins: remove the joining of `capacity run` altogether. Nothing found here argues for keeping it.

## Checks

| Check | Result |
|---|---|
| `stage-reach.py` | exit 0: no contract file, no native input |
| `joining.test.ts` (rows in `joining.json`, oracle `joining.py`) | not run; queued after the record stage's tests |
| red on live, `would-promote.py`, `landing-renews-tools.py`, `restarts-services.py` | not run yet |

## Who else joins (read, 30 December, 23:45)

`L` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`. Records: the hub's kept runs, 30 December 00:00 to 23:43 local+UTC stamps `0000036Z` to `2143247Z`, counted with `count-joined-runs.py`.

| Caller of the single flight | What makes two calls equal | Folder walked | Can two equal calls join? | Records looked at / joined |
|---|---|---|---|---|
| `capacity run` (TypeScript) | the walk of the working directory | the cwd | **no at the root** (measured once); yes in a small folder (tried) | 1,432 / 0 |
| `capacity run` (native) | the same walk, same limits (`directory.rs`, `entry_budget`) | the cwd | no at the root (read; not tried) | in the row above |
| `run`, `run-many`, `affected` | the plan's task keys (`planFingerprintV1`, `L/🧭️invocation/🗓️schedule/🟦️.ts:24-28`) | none | yes | no such run in the records |
| `cargo` that compiles | the source closure of the selected packages (`cargoFingerprintV1`; `planScheduledCargoV1` answers `unresolved:` when the graph cannot be read, `:73`) | the closure | yes | no `cargo` run in the records |
| `cargo metadata` | the inspection's label (`L/🌡️host-capacity/🟦️.ts`) | none | yes | – |
| `test-rust` | the source closure | the closure | yes (also merged) | none in the records |
| `test-file`, Rust rows | the source closure (`L/🔬️test-file/🏃️run/🟦️.ts:330-336`) | the closure | yes | 126 `test-file` / 0 (most are not Rust rows) |
| `test-file`, other rows | no single flight | – | no | the same 126 |
| `typecheck` | **no single flight at all** (none under `L/🔬️typecheck`; only the producing of generated inputs goes through `run-many`) | – | **no** | 29 / 0 |
| `stage test`, `stage typecheck` | they call the test file and the type check above | – | only as those | 51 `stage` / 0 |
| MCP preparation and catalog | a key of tool and settings | none | yes | not separate records |

The walk, `L/🧭️invocation/🗓️schedule/🟦️.ts:39`: `if(++visited>policy.fingerprintEntries)return"unbounded:"+randomUUID();`. Its limit, `:225-226`: `megabytes=min(512, asked)`, `entries=floor(50000*megabytes/512)`. It applies to `capacity run` only.

The one "joined" of today's count is my own trial: the outer run's record holds the text of the inner pair. **No genuine joined run in any record.**

The graph read of the resident service is a `capacity run` at the root (`graphReadCommandV1`): it can never be joined that way. Two agents' `repo show` go to the resident graph service, which was not examined here.

## Smallest clean mending (no code yet)

1. **`capacity run`:** remove the joining, as recommended. The walk and its booking go with it, and nothing is left that reads 39 s for nothing.
2. **If joining must stay there:** the caller names its inputs (`joinable` with a list of files or one folder); nothing walks the cwd. A named folder that is or holds the checkout is "not joinable" before the first entry is read; a walk that still passes its limit says so once, in words, instead of a silent random key.
3. **Type checks, the case that is real on the hub:** the type check already knows what it compiles: the selected files and the settings it writes for the compiler. A key over those files' contents and that configuration, put into the same single flight as `run`, joins two equal checks with no walk. An unknown or unreadable input answers "not joinable" at once. Worth building only if equal checks do run at once; the records of one day do not show how often.

**Dropped, replaced by `capacity-run-starts-what-it-is-asked-stage`** (31 December; decision of the main session). The old stage folder is left.
