# 🤫️ `repo fleet status` says when a machine that only receives begins to send (31 December)

Stage `~/.local/share/semio/a-silent-machine-that-sends-is-said-stage` (prepared, not landed). Red check: `…-red-CHECK-ONLY-stage`. Reporting only: the change reads the store and prints. It calls no mesh and switches nothing.

## What it does
- Declared list `🖥️hosts/🤫️silent-machines/🔣️.json`: m01, m02, m06, m11, m12, m17, m20, m22, each with `sinceMs` = the hlc time of its last journal entry (checked against all its segments, 31.12.). A machine not listed gives no finding.
- Finding `silent-sends`, severity alert: a journal entry newer than `sinceMs`, or a fresh attestation, newer than `sinceMs`, with a ground other than `unsealed` (`ok` included). An absent ground is unknown.
- Text (EN, DE): since when, how many ("at least N" when cut), and: tell the coordinating person at once; `repo fleet mesh call <machine> sync-off` stops it; leave it off until it is decided together what happens to the unsent work. `sync-on` is not named.
- Reads at most 262,144 bytes from the end of the newest segment only, backwards, up to the first older entry.
- An unreadable or missing journal or attestation gives no finding and no failure. For the attestation this now holds for every machine (before, an unreadable one failed the view).

## Files (all below `…/🚢️fleet-status/🖥️hosts/`)
- New: `🤫️silent-machines/🔣️.json`, `🧪️tests/🤫️silent-sends.test.ts`, `🧪️tests/🤫️silent-sends.py`, `🧪️tests/🧫️silent-sends.json`
- Changed: `🟦️.ts`, `⌨️command/🟦️.ts`, `📇️summary/🟦️.ts`, `🧬️schema/🔣️.json`

## Landing
`stage-reach.py`: clean (contract 0, rust 0, native 0, worktree 0), but **more than one landing step** for slow machines, apart, in this order:
1. `🤫️silent-machines/🔣️.json` (new)
2. `🧬️schema/🔣️.json`, `📇️summary/🟦️.ts`
3. `🟦️.ts`
4. `⌨️command/🟦️.ts`

## Extra time, real store
The staged code, copied with its imports to a scratch folder, without the scheduler: reading the 8 journal ends takes 8.6 ms (median of 20). The whole collection with and without the list differs by less than its noise (median of 16: 52 ms with, 58 ms without). On 31.12. it gave no `silent-sends` finding.

## (b) Self-installed files without a landing: not in the same place
Not at little cost. `self-installing-bell.py` needs the hub's landing records (`~/.local/share/semio/*-rollback-*` and the stage trees, hashed per file), a kept reading position, and the new journal lines of all machines. `fleet status` keeps no state and writes nothing; without a position it would have to re-read hours of journals on every call. Better: a service that already runs compares and publishes a small record, and status shows that record as a finding.

## Not run
No type check, no build, no whole suite, no real `repo fleet status` with the staged text. The Python oracle ran directly with `.venv/bin/python` on the first six cases (2 tests, exit 0); it was not run again after the two cases of g1-m01 were added (only its functions were called on them: same result and EN/DE lines).

## Open doubts
- Only the newest segment is read. Right after a new segment begins, the count is low, and 0 while it holds no whole entry.
- The finding stays until the machine is taken off the list, also after `sync-off` or after an agreed restart.
- It relies on each machine's own clock (hlc).
- The eight keep their old `receive-only` warning beside this.
- Nobody is told unless someone looks at status; it is no bell (see below).

## The case of g1-m01 (31.12., 07:21)
The stage names it. It does not look at who is `unsealed` now: it compares the journal with the declared `sinceMs`, whatever the machine reports; a ground of `ok` is a second reason. No program change was needed.
- Two cases added to `🧫️silent-sends.json`: before (`unsealed`, nothing new: silent), after (`ok`, sync off, new entries: named).
- The oracle's functions on the real records (13:53): `g1-m01 was to only receive since 2026-12-25T07:21Z, but it sends: at least 575 journal entries are newer than that, the first one read from 2026-12-31T08:48Z.` with the sentence about `sync-off`.
- What the line does not say: the true number (2,929 newer entries in the newest segment) and the true start (07:21 local, 06:21Z). The byte limit reads only the end. It stays named after `sync-off`, although the text still advises it.

## How a running service could ring (not built)
1. Who: the `ready` role on g1-server only; it already files bilingual fleet blockers, once per cause (`📣️blocker-report`), seen in `repo://blockers`.
2. Change: export the reading of attestations and journal ends from the hosts view, and call `silentSendsFindingsV1` there on a clock of its own (about 10 ms a pass).
3. Each newly named machine files one blocker, keyed on machine and `sinceMs`, with the finding line as its text.
4. The reporter takes only stage outcomes today: it needs a second kind of occurrence, or its `submit` port used directly, with test vectors.
5. Limit: a blocker is read, not pushed; a real bell needs a notice that reaches the coordinator by itself, and it is silent while `ready` itself is down.

## Test runs
| Side | How | Result |
|---|---|---|
| Red (new tests, live's text) | light keeper, turn `shared-1798694914-e3d3` | `OFFICIAL no`, exit 1: 0 pass, 1 fail, 1 error |
| Green (7 files) | light keeper, job `a-silent-machine-that-sends-is-said-stage-47a8680e-1798721677753` | **not run yet**: the line is paused (little disk on the hub) |

The red run fails because live lacks the feature: `Export named 'HOSTS_SILENT_V1' not found in module …/🖥️hosts/🟦️.ts`. It is an import failure, so it shows that the names are missing, not how live behaves case by case. It ran before the two g1-m01 cases were added. The other `(fail)` lines in its job log belong to other files of the shared turn.

My two direct runs were ended (67532, 67533); the first green job was dropped and queued again after the new cases. Bases checked against live: 8 files, none off.
