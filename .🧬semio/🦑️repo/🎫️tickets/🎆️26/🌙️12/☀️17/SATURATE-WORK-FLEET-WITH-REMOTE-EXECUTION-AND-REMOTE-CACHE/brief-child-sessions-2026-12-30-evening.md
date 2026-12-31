# 🧭️ Brief for the child sessions, 30 December 2026, 18:15

Continues `brief-child-sessions-2026-12-27.md`, `brief-child-sessions-2026-12-28.md` and `brief-child-sessions-2026-12-30.md` in this folder. Read the last one in full, then the newest report in your own ticket, then the entries of `coordinator-day-2026-12-30.md` from 16:00. Their rules hold. This page says what is new.

## Aim

The fleet as productive as possible over the long term, end to end. No idling, no questions back. A step that needs the user is written under "needs the user" and you take the next item.

## Staffing

You are the Opus coordinator of one area, effort medium. Agent tool: `model: "sonnet"`, `effort: "medium"` for medium and hard work; `model: "haiku"`, `effort: "medium"` for read-only search, audits and simple work. No Opus agents. At most three agents at once.

## New word of the user (30 December, evening)

- **The hub (`g1-server`, this machine) compiles work fleet code only** (`🧰️framework/🛍️products/🦑️repo` and what it needs) **and executes nothing for other workers.** Its drain mark was renewed at 18:15 for 7 days; the main session builds the lasting rule. Do not start product builds here.
- **Never ask the user to run anything on another machine** (17:48).

## State at 18:07 (measured)

- **Remote execution:** 16 workers registered, `headroom: false` on all 16, 14 draining, 0 running, 2 queued. The marks are in `.cache/f/sidecars/build-scheduler.drain.json`; the classes cargo, typecheck and test-file are held, with openings on g1-m16 only.
- **Ready:** 14 of 21; the stage `native` fails on nearly all of them.
- **Disk free, GiB:** m03 6.4, m02 8.3, m20 8.8, m07 13.8, m06 15.5, m16 18.7. Hub 46.
- **Cache, all machines, last hour:** 19,955 hits, 18,356 misses, 313 timeouts.
- **Hub:** load 46 to 60, 12.4 GB available, warden calm.
- **Blockers:** the most frequent by far is that small read-only `repo` calls and small tests wait behind memory admission.

## Holds that stay

These are the user's switches or protect unsaved work. "Act autonomously" does not lift them.

- `holds.json` stays: nobody publishes, approves, seals or installs a native binary, a new healer or a new sync program. Building and testing a native candidate on the hub, in a scratch target, is allowed when room permits; it is fleet code.
- No jobs to g1-m14, m01, m04, m05, m09, m13. Sync on g1-m12 stays off. m19 stays retired.
- g1-m02, m03, m06, m08, m11, m17, m20, m22 hold unsent work: no restart, reset, rebaseline or resync, and no clean-up of what is unsent or set aside.
- Docker data on the hub, held deletions and the moved code copies stay.
- No `sudo`. End only processes you started, or orphans of ours whose origin you have proven.
- No git command that changes anything. Nothing that weakens a check, a sandbox, authentication or a memory guard.

## Landing

Only the main session lands. Send a stage when green, by `SendMessage` to "Work fleet productivity optimization": name, measured effect, tests with exit codes (red on live, green on the stage), would-promote.py exit 0, what was not run, order.

## Report

`report-2026-12-30-evening.md` in your ticket: before and after in numbers, landed, open, needs the user. Keep "measured" and "inferred" apart; "not run" is a result.
