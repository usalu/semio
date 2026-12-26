# 🙅 Compile health: a fault of one machine is no verdict on a crate (2026-12-25)

## Verified counts (revision `tree-20261225T1200`, per-origin `compile-health.json`)

| Cause | failed | blocked | total job records | machines |
| --- | --- | --- | --- | --- |
| disk floor, exit 75 | 299 | 571 | 870 | g1-m01 849, g1-m07 21 |
| `jsdom` missing | 28 | 75 | 103 | g1-m14 |
| profile owner required | 10 | 38 | 48 | g1-m01 |

The totals equal the survey (870, 103, 48); rows moved from `failed` to `blocked` since it. The crate rows these made are `(cargo)` rows with status `broken`: 554 disk, 67 jsdom, 48 profile. `(cargo)` rows never opened tickets or carried blame.

## Cause

Paths below `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/`.

- `🏥️compile-health/🏃️round/🟦️.ts`: any run with a non-zero exit, no compiler message and nothing built became a `failed` job; the exit status was stored but never judged.
- `🏥️compile-health/🟦️.ts` `healthMergeV1`: such a job became a broken `(cargo)` row, unless its text matched `failures.retryable`, which made every crate of the job `blocked`. The disk refusal matched nothing.
- `🏥️compile-health/🚧️failures/🟦️.ts`: after three identical faults the job was `blocked` for 6 h, and the round held it for **every** machine.
- Nothing kept a machine without disk space or dependencies from claiming jobs.
- The refusal is already typed: `repo cargo` exits 75 (`⌨️command/🦀️cargo/🛤️session/🪝️hooks/🦀️.rs`, `host_guard` and `capacity_fault`). No new code was needed at the source.

## Change

- Policy `failures.resource`: exit codes `[75]` and the capacity notices. A refusal without a compiler message yields the job: no row, ticket, blame or cover. Compile errors are recorded as before, also at exit 75.
- A refused machine pauses the job, takes it at most `blockAfter` (3) times per revision and ends the round after three refusals in a row. Other machines own it instead.
- New `💪️fitness/🟦️.ts`: no jobs below the disk floor of `repo cargo` (8 GiB, read from its policy) or with a dependencies stage that is not ready. The record says why (`unfit`, en and de) and withdraws this machine's verdicts that name no compiler message.
- Fleet status: unfit machines and `notJudged` jobs (refused by every fit machine) with their reason; schemas of compile health and fleet status extended.
- A record that calls an exit-75 job `failed` or `blocked` is read as `yielded` and its rows are dropped (machines still on old code).
- Also fixed: `repo fleet schedule` rejected `--lang=…` (an existing test was red).
- `Repository Cargo ingress unavailable` (stale installed binary) behaves as before.

## Do the wrong rows clear by themselves?

Old code: only when the revision changes (new landing or the next 12 h window); within a revision they stay, and `blocked` jobs are held for all machines for 6 h. With the change: the disk rows disappear on first read. Replayed on the live store, the section showed 40 broken and 105 blocked rows, none of them disk or jsdom, and one profile row (g1-m01), which goes when g1-m01 runs a round as an unfit machine. No migration script.

## Effect on today's fleet (replayed, dependencies stage assumed recorded as done)

Unfit: g1-m01 (6.7 GiB free), g1-m12, g1-m14 and g1-m20 (`ready.json` waits in the dependencies stage). g1-m20 did complete jobs today with an older install, so the rule costs that capacity until its stage passes.

## Tests and gates

- `bun test` over the eight compile-health test files in a scratch overlay of the live tree with the stage applied: 59 pass, 0 fail, exit 0. The new `🧪️tests/🙅️refusal/` (fixture, Python oracle, test) failed first for lack of `💪️fitness`.
- `repo land check <stage>`: **refused**, nothing applied. `tests`, `typecheck`, `suite-law`, `limits`, `dangling-imports`, `debug-lines` passed (five test files are reported red on the live tree too); `lock-sync` failed: the locks of `🌎️hub` and `🏢️semio-tech` do not list the `✏️s/🔌️plugins/🪺️nest` 2d and 3d TypeScript packages. The stage touches no manifest.
- Run record: `.cache/f/runs/20261225T203125680Z-38960-l86g7u`.

## Not landed

Stage `/private/tmp/claude-501/s/652162635116/scratchpad/hy`, held for the coordinator's common batch (no landing, no rollback id).

Not verified: behaviour on another machine (nothing landed); `statfs` of the home volume against the volume `repo cargo` judges; Windows and Linux; why g1-m01 lacks a profile owner (presumably its old installed binary).

## Follow-up: judge the fault, not the readiness stage

Decision: g1-m20 completed jobs while its dependencies stage waits, so the stage state must not idle a machine. The dependencies rule is gone; a run without a compiler message that cannot resolve an installed package (`Cannot find package|module '<bare name>'`, not a relative or absolute path) is refused like exit 75, with the same limits. The disk floor stays.

- Stage `~/.local/share/semio/health-refusal-stage`, on top of the checked stage (copy: `~/.local/share/semio/health-yield-checked`). Its bases are the checked stage's contents.
- `bun test`, eight compile-health test files, checked stage plus this one: 60 pass, 0 fail, exit 0. No `repo land check`: the batch runs the gates.
- The scratchpad stage `hy` was changed at 21:57:50 to this newer content, about when the batch started at 21:58; the coordinator was told. If the batch read it then, this follow-up stage has nothing left to do and its bases will not match.
