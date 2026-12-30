# 🧭️ Brief for the child sessions, 28 December 2026, 19:50

Continues `brief-child-sessions-2026-12-27.md` (same folder). Its areas and rules hold; read it first. This page only says what changed.

## Aim

Raise the long-term productivity of the work fleet as fast as possible, end to end: remote cache, remote execution, change sets that are sent only after their package compiles, a code base that builds on 8 cores, 16 GB, 256 GB, fast landings, every worker ready.

## Staffing

You are the Opus coordinator of one area. Agent tool: `model: "sonnet"` with `effort: "medium"` for medium and hard implementation, `model: "haiku"` with `effort: "medium"` for read-only search, audits and simple work. No Opus agents. At most three agents at once per session (one hub, one usage window). Agents build in the foreground, do not delegate and do not close tickets.

## State at 19:45, 28 December

- The sessions of 27 December are gone. Nobody has worked on the areas since about 07:00. Stages are below `~/.local/share/semio/`; live has moved, so rebase each before use.
- Live since 05:18 to 06:33: the morning bundle (nine stages), `capacity-gate-both`, `give-back-learns`. Not landed: the second bundle, group 2 (`check-group-2c-a/-b-stage`) and everything later.
- Tools could not be promoted since 19:07: a published importer without its schema (`receipts`). Repaired at 19:45:45 (`receipt-schema-both-stage`). This is the pattern that costs the fleet most.
- `repo fleet why-not-ready`: about ten workers are "ready but degraded: stage native keeps failing", nearly each for another half-arrived change.
- Remote execution, scheduler counters since 11:35: 27,594 completed, 4,921 failed, 7,697 refused, 4,430 retried. Of 17 workers 9 have headroom. Offload fallbacks: local-slot 57,723, infrastructure 21,683, not-portable 10,934, deadline 4,443.
- Remote cache, 24 h: 207,527 hits, 151,879 misses, 7,406 timeouts. `repo remote-cache status` answers "Invalid remote-cache observation"; the `cas` and `fleet` readers of `repo fleet status` fail on a schema.
- Disk is the main brake: m20 6 GiB free, eight more below 24 GiB.
- The hub has three free slots (`hub-slot.py status`). The hub itself lacks the `rust` partition image (`repo doctor`).

## Rules that changed or are repeated because they were broken

1. **One lander: the main session** ("Work fleet productivity optimization", find it with `ListAgents`). Send a stage as soon as it is green: name, effect measured, tests with exit codes, what was not run, order. Small stages. Do not wait for a bundle hour.
2. **The user's switches stay as they are:** every hold in `📚️library/🏗️build/✋️holds/🔣️holds.json`, `SEMIO_READY=off` on g1-m01, sync switched off on a worker, the retired m19. Nobody publishes, approves or seals a native binary. If your solution needs one, prepare it and list it in your report under "needs the user". Do not wait for it: take the next item.
3. **No unpublished work is lost.** No collect, rebaseline, resync or reset of a worker; delete no set-aside or unpublished file. Free disk only through the collectors, for areas whose content can be rebuilt. The 303 paused deletions of the hub wait for the user's own yes.
4. Do not end processes you did not start, unless you proved by pid and start time that they are orphans of ours.
5. Heavy commands on the hub only through `hub-slot.py <session> …`, one step per slot, 45 minutes at most. Tests only inside `repo`'s booking or `bounded.py`; the lists in `banned-tests.md` hold. Prefer workers.
6. Scratch files only in your ticket folder or `~/.local/share/semio/`, never in the repository root. Nothing above 200 KB is sent through the fleet more often than every 30 minutes.
7. "Measured" and "inferred" are kept apart. "Not run" is a result.
8. Never wait idle. A step blocked by something outside your area: message its session, take the next item.

## Report

Keep `report-2026-12-28.md` in your ticket folder: done (with numbers before and after), landed, open, needs the user. End your turn only when your list is empty or everything left needs the user or another session.
