# 🧾️ Owed stages, 31 December 2026, state of 05:10

Nothing was landed. "Now" means the stage as it lies in `~/.local/share/semio` at 05:10; sums are SHA-256 as `FAST-LANDINGS-AND-TESTS/stage-sum.py` computes them. Files were compared byte for byte with live.

## Table

| # | Stage (without `-stage`) | Sum now | Same on live / differ / missing | Rebase | Tests | Waits for | Ready |
|---|---|---|---|---|---|---|---|
| 1 | `snapshot-lanes-are-copied-in-portions` | `16beb435…` | 4 / 4 / 4 | done (mechanical, below) | own 18 green; older 53 files ran on the previous sum: red cases equal to live, 3 files killed | types; the 3 killed files | no |
| 2 | `an-idle-lane-is-taken-over` | `39e6e56e…` | 3 / 4 / 4 | none; it lies on stage 1 | own green (with stage 1, 02:50); older not run; red proof not run | stage 1, types | no |
| 3 | `cache-disk-is-declared` | `79f06e0b…` | 0 / 2 / 0 | none | green | the coordinator's word (see below) | yes, but for that word |
| 4 | `a-foreign-owner-stop-first` | `a5b17505…` | 0 / 1 / 4 | none | own done; 65 touched files running | types; the 65 files | handed over with two gaps |
| 5 | `closures-are-derived-beside-the-take` | `d73bd905…` | 0 / 1 / 11 | after 4 (same `🟨️.mjs`) | fast-landings: 4 of 20 files red in a shared turn | 4; the coordinator has it | no |
| 6 | `the-plan-limit-asks-the-given-host` | `33691e14…` | 0 / 1 / 4 (lies on 5's text) | after 4 and 5 | `given-host` 4 pass in a shared copy (04:07); own red and green runs not found | 4, 5 | no |
| 7 | `records-are-checked-while-one-project-computes` | `36439ca0…` | 0 / 5 / 5 | none (holds no file of 4) | own 6 files OFFICIAL yes; `alone-fresh` and `cap` red on the stage, green on live | the coordinator has it | no |

Stages 5, 6 and 7 were not run here; their test cells come from `FAST-LANDINGS-AND-TESTS/waiting-stages-2026-12-31.md` and from logs that already lay there.

Decisions on record: no hold of the user names any of these stages. `a-foreign-owner-stop-is-not-swallowed` lands no more (replaced by 4). Order: 4 before 5 before 6.

## Stage 1: the rebase, and which papers still count

Live's `📸️snapshot/📖️texts/🔣️.json` already held stage 2's text (the key `lane.taken` beside stage 1's). Stage 1's copy of that file was replaced by live's, and both `stage.json` files now record that base. Sum of stage 1 went from `82917124…` to `16beb435…`; stage 2's sum did not change. Stage 1 plus stage 2 laid together give the same bytes as before (compared with `an-idle-lane-is-taken-over-on-portions-CHECK-ONLY-stage`, 21 files).

| Paper | Made for | Counts now |
|---|---|---|
| own tests of both stages, union stage, OFFICIAL yes, 5 files, 02:50 (`FAST-LANDINGS-AND-TESTS/🗑️generated/lanes-both-own.log`) | the bytes of 1 plus 2 | yes, for both landed together |
| would-promote ok 02:35 (`…/promote-together-023527.log`) | `82917124` plus `39e6e56e` | yes, for both together: the same bytes |
| own tests of stage 1, 3 files 18 pass, 04:49 (`🗑️generated/owed-stages/lanes1-own.log`) | `16beb435` | yes. Last line says OFFICIAL no only for "a loaded file is live's" (3 unchanged files of `🚑️early-repair` and `🚦️ready`); 0 live texts of changed files were reached |
| red proof of stage 1, 04:57 (`…/lanes1-red.log`): `progress-wait` 1 pass 3 fail, `copy` 0 pass 1 fail; `beat` 4 pass because `💓️beat` is live already | `16beb435` | yes |
| older tests, 53 files, 02:17 to 03:19 (`…/lanes1-older.log*`, live side `lanes-live-older.log*`) | `82917124` | not strictly. The only change since is one added message key that no program of stage 1 asks for |
| `graph-integration` green 03:19 | `82917124` | same as the line above |
| types, joint checks 6 and 9 | `82917124` | no (failed, with other stages in the same copy) |
| types, joint check 21 (04:44) | `16beb435` | no result: its output was empty at 05:08 |

Older tests, previous sum, compared case by case: 53 files, 32 green; 18 red with the same failing cases as on live's text; 3 ended with 137 (killed, as the guard does for a program that reads live's text of a changed file; cause not looked into): `📥️caller/🎯️flow-task`, `📥️caller/🎯️static-task`, `📸️snapshot/🪪️producer-grant`, each `held.test.ts`. On live these three give 1 fail, pass, pass.

## Stage 3: complete but for a decision

- Test: `flag-contract` 3 pass, OFFICIAL yes, landing STOP native 2 (`~/.local/share/semio/light-turns/jobs/cache-disk-is-declared-stage-a101f724-1798687875.log`). `🏗️build-surface/🟦️.ts` beside it has 0 cases.
- Types: the stage changes no TypeScript. Compile proof of the six fleet programs with this sum: exit 0, 31 December 00:02 (`EVERY-WORKER-READY-AND-SELF-HEALING/release-adoption.md`). The red proof is the build error without it.
- Rust test `build_surface::build_report_schema_is_listed_and_serves_the_authored_document` is red with the stage, for a resource no code registers; on live not run.
- To decide: two native inputs (stage-reach STOP). `native-candidate-for-the-user.md` says of `mcp-cache-disk` (same aim, other order and deadline, marked HOLD) that it waits until it is seen that it does not make machines reinstall their programs by themselves. Whether that also holds for this stage is not written anywhere.

## Handover: stage 4, `a-foreign-owner-stop-first-stage`

- Sum `a5b175057d4b62adb1b67dd941c05098af3adc6c0e03937b9f416672b1a9f5e1` (the older page's `561182d6…` is out of date).
- Files, under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/`: `🟨️.mjs` (changed), `🧪️tests/🎯️foreign-owner-stop/` `🟦️.ts`, `🐍️.py`, `🔣️.json`, `🧬️schema/🔣️.json` (new).
- Landing: one step (one program file). Stage reach clean; graph version not moved.
- Tests (logs in `~/.local/share/semio/light-turns/jobs/`): stage, `set-aside` 3 pass, `foreign-owner-stop` 2 pass, `too-heavy` 6 pass 1 fail (`a-foreign-owner-stop-first-stage-f802e8f6-1798687872.log`); red on live (`a-foreign-owner-stop-first-red-CHECK-ONLY-stage-4a1f7ade-…`.log, 1 pass 1 fail); `too-heavy` on live 5 pass 2 fail (`too-heavy-live-CHECK-ONLY-stage-9e162186-…`.log). The stage's one failure fails on live too.
- Would-promote ok 04:56 (`FAST-LANDINGS-AND-TESTS/🗑️generated/promote-together-044330.log`).
- Not run yet: types (joint check 24, running); 65 of the 68 touched test files (running since 04:57, `🗑️generated/owed-stages/foreign-touched.log`; list `owed-stages-2026-12-31-runs/foreign-touched.txt`).
- Roll back: put back `base/d906b0772d954170f8faf465043cadc3a5120c11b16ac41c356247c47814bcd3` of the stage as `🟨️.mjs` and delete the four new files.

## Stage 4: the touched tests, 05:56

First run of the 65 other touched files on the stage (`🗑️generated/owed-stages/foreign-touched.log`, results in `owed-stages-2026-12-31-runs/foreign-touched.results.json`): 48 ran, 43 green, 5 red; 17 did not run (groups ended: memory 536 and 581 of 512 MB, 1,051 of 1,024 MB, 20 minutes). The 5 red files on live's text (`foreign-red-on-live.log`): the same failing cases, so none is the stage's. The 17 files run again with 1,536 MB and groups of 3 (`foreign-notrun.log`). Types: clean (the coordinator, 05:5x).

| File (under `🕸️graph/📥️inference/`) | Stage pass/fail | Live pass/fail | Judgement |
|---|---|---|---|
| `📥️take/🧪️tests/🎣️fetch-first` | 3/1 | 3/1 | red on live, same case |
| `📥️take/🧪️tests/🔬️stale-line` | 1/1 | 1/1 | red on live, same case |
| `📦️project-nodes/🧪️tests/🔭️look-job` | 2/2 | 2/2 | red on live, same cases |
| `🧭️script-inputs/🔌️provider-closures/🧪️tests/🛃️preflight` | 0/2 | 0/2 | red on live, same cases |
| `🧭️script-inputs/🧪️tests/closure-answer-refresh` | 5/1 | 5/1 | red on live, same case |

## Stages 1 and 2, 05:55

would-promote ok 05:31 for the present sums `16beb435…` and `39e6e56e…`, together with two other stages (`FAST-LANDINGS-AND-TESTS/🗑️generated/promote-together-051010.log`). Types: fast-landings' joint check 34 holds both present sums; waiting for its place.

## How the runs are repeated

`owed-stages-2026-12-31-runs/run.sh <label> <stage> <list file>`; the lists lie beside it.
