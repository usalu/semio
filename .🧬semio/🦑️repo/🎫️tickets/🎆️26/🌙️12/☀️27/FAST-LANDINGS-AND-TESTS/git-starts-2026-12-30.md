# 🌿️ Where our TypeScript starts git, and what hangs (30 December 2026, 11:20 to 11:29)

"Measured" is run or seen; "read" is from the code. Made by a search for quoted `git` in all TypeScript and `.mjs` of the repo modules and of the framework's process module, tests left out: 105 starts. A command held in a variable under another name is not found.

## What hangs (measured on the hub, limit 6 s)

| Question | Monitor as configured | Monitor off |
|---|---|---|
| `ls-files`, one folder | no answer | 1.0 s |
| `ls-files --others`, one folder | no answer | 0.4 s |
| `check-ignore` (with the index) | no answer | not measured |
| `grep`, one folder | no answer | 1.0 s |
| `diff --name-only`, one folder | no answer | 1.1 s |
| `rev-parse`, `cat-file`, `check-ignore --no-index` | 0.1 to 0.2 s | |

- Seen hanging: `git ls-files` of the healer's disk sweep, at least 39 s (11:28).
- `repo capacity status`: starts no git (no such child in a watch of its run). The summary took 1.0 s, the full answer 9.2 s; the cause is another. `repo fleet status` 1.2 s.

## The starts, by the way they take

| Way | Places | Today | With the stage |
|---|---|---|---|
| `runToolSyncV1`, `runToolV1`, `startToolV1`, the funnel of owned commands: all take their environment from `🧰️tools/🌿️environment/🟦️.ts` | 58; among them `🕸️graph/🧾️registry-consistency:245,272`, `📏️incremental/⌨️command:175`, `🩺️preflight/🔁️graph-laws:345`, `🪞️parity/🏃️collect:45`, `🧹️normalization` (6), `🔍️discovery` (4), `⚖️laws` (5), the acceptance censuses (10) | 15 switch the monitor off by themselves in the same line (among them `🧭️selection:53`, `🏗️bazel/📜️script.ts`, `🕸️graph/🔏️seal/📥️membership:20`); the others that read the index wait WITHOUT END, for they give no limit | off for all |
| direct, with a limit | `🔬️test-file/🟦️.ts:210` (30 s, then "none"; CORRECTED 11:29: it only names, for a Rust file that is already refused, the crates that include it; without an answer the refusal stands with exit 2 and lacks the hint, so no wrong green), `🔬️test-file/🧰️needs:78` (30 s), `🎭️stage-run/🐑️clone:34`, `🧹️cache-gc/🏃️runner:83`, `🔍️candidate-discovery:214`, `🛡️ticket-output-guard:52` | wait until the limit, every time | off |
| direct, no limit | `🚧️testkit-leaks:123`, `📏️path-envelope/📐️budget:34` | wait without end | off, limit 120 s |
| no index read | `🪣️stage-sweep:97` (`cat-file`), `🧱️held-puts:55` (`log`), `🚉️land:396` (`merge-file`), `🕳️missing-targets:134` (`--no-index`) | not affected | unchanged |

## Named only, not in the stage

- Sync (`🤝️shared-worktree`): `🧩️change-group/🔌️adapters:64`, `🧩️change-group/📮️courier/🔌️adapters:33`, mesh `🧹️build-outputs/🟨️.mjs:56`, mesh `🧺️lost/🟨️.mjs:9`. `🛬️arrival/🏃️check:22` is off already.
- Healer (held): `🧹️disk-sweep/🟨️.mjs:77`.
- `commit` and `micro-commit` (`gitSpawnEnv`, 15 places): they write the index and belong to the archivist.
- Rust programs: not searched.

## The stage: `git-asks-no-monitor-stage`, 14 files, stage-reach clean

One function (`🌿️git/🔕️monitor`) hands git `core.fsmonitor=false` through `GIT_CONFIG_COUNT`, keeps other settings given that way and a caller's own choice, and sets `GIT_OPTIONAL_LOCKS=0`, so a mere question never rewrites the index without the monitor's mark. No general limit was added to the tool runs: among them are long ones, and without the monitor nothing known waits.

Test: a scratch repository whose monitor is a program that takes the question and sleeps; same bytes on live and on the stage; eight ways. A scratch run of the stand-in alone: five kinds of question hang, none with the monitor off. The `🥀️strays` test of the collector is left out while clean-ups are stopped; its one changed line only adds the environment.

## Beside it: `our-git-never-waits-for-the-monitor-stage` (lean-builds, 29 December, 51 files, not landed)

The same aim by another way: every start names the setting itself. Eight files are in both stages, so the two must not land together. Theirs also covers the commit tools and Rust programs. Its objection to the shared place, that a question for the setting itself would read "off", meets no code in the library today (searched 30 December, 12:26). After ours is live, only its remainder is of use: commit tools, Rust.

### What is left of it (12:55, by its list of files; named, not to be built)

- Commit tools: `🎛️commands/📝️commit/🌳️git/🟦️.ts` and `📊️metrics/🔀️deltas/🟦️.ts`, 15 starts in TypeScript, all through `gitSpawnEnv` (`🏃️process/🌿️environment/🌳️git/🟦️.ts:24`): one line there would do. They write the index; the archivist's decision.
- Rust, four files: `📝️commit/🌳️git/🦀️.rs`, `🧹️code-style/🦀️.rs`, `🧼️workspace-cleanup/🔌️tools/🦀️.rs`, `🧩️units/⌨️command/🚏️plan/🚪️public/🦀️.rs`. They wait for the yes to native builds.
- Worth keeping from it: its list which git questions ask the monitor (`🧪️tests/🧫️fixtures/🌿️git-monitor.json`).

The old stage must not land (main session, 30 December).
