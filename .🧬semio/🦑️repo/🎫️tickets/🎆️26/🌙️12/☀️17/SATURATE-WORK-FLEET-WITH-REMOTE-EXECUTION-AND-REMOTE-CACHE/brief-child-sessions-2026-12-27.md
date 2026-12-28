# 🧭️ Brief for the child sessions, 27 December 2026

The user wants the long-term productivity of the work fleet raised as fast as possible. Five sessions, each: Opus coordinator, Sonnet 5.6 agents (effort medium) for implementation, Haiku 5.5 agents (effort medium) for read-only searches and audits. The main session (coordinator of the ticket, "Work fleet productivity optimization") lands everything.

## Areas (who owns which files)

| Session | Area | Owns |
| --- | --- | --- |
| `remote-cache-exec` | remote cache and remote execution | `🏗️build/🌐️remote-cache`, `🏗️build/🗄️cas`, `🌐️remote-execution/🗓️scheduler`, `🚀️offload`, `🗄️content`, `unit-cache/🛰️fleet` |
| `change-sets` | logical change sets, published only when they compile | `🤝️shared-worktree/🔁️replica` without the sidecars |
| `lean-builds` | code base and builds that fit 8 cores, 16 GB, 256 GB | crate and package splits, `typecheck`, disk budgets and collectors (`caching/💾️storage`) |
| `fast-landings` | landings and tests fast and off the hub | `🏗️build/🚉️land`, `🔬️test-file`, `🗂️suites`, graph reads |
| `worker-readiness` | every worker ready, blocker list empty | `🛰️sidecar/🚦️ready`, `🚧️blockers`, `🚢️fleet-status`, promotion of the sealed tools |

A file of another area: ask its session (`SendMessage`), do not edit it. `workers-stay-awake` (running) owns the awake duty in the sidecars.

## State at 04:50

- Hub (this Mac, `g1-server`, 10 cores, 32 GB) coordinates nearly every build, serves cache and scheduler, and is the bottleneck: load 60 to 78, memory short. Workers: about 160 cores report, 55 to 75 used, 2 to 20 remote jobs on 130 slots.
- Live since 20:44: `first-aid-stage`. Landing now: `5a8` (5a3, hub load, dispatch, upload backoff, bounded store collection). Queue behind it: `common-batch-7-stage` (held installers, ready workers serve, last good version serves, up to 24 waiting remote units lend their job slot), then `crates-day-stage`. Ready behind them: `focus-local-stage`, `cache-auth-stage`, `workers-stay-awake-stage`, `growth-loop-stage` (Rust not compiled), `diagnostic-warning-stage`, `replica-created-stage` (6 of 7 Rust tests not run), lost-work and norm stages. All under `~/.local/share/semio/`.
- Measured causes and dead ends: `coordinator-day-2026-12-26.md`, `dispatch-`, `cachewedge-`, `growth-*`, `hubload-`, `fleet-observation-`, `disk-`, `workers-`, `blockers-2026-12-26.md`, `lost-work-*.md`. Read what concerns you before you measure again.

## Rules

- `CLAUDE.md` holds: no git command that changes anything, no worktrees, no edits of `AGENTS.md`, everything through `repo`, work inside a ticket of your own (read `repo://goals`, then `ticket_open` or `ticket_reopen`).
- **Never edit the live tree in the repo library:** each edit makes all workers restart their tools. Work in a stage: `repo land checkout <stage> <path>...`, `repo stage typecheck`, `repo stage test`. Base it on `b7-source-stage` (the rebased common-batch-7; `check-b7-stage` is it together with 5a8) where files overlap (`land-chain-stage.py`). Small, independent stages, each useful alone. Before you report a stage: typecheck over the whole stack with exit 0, all its tests green or shown red on live.
- **Only the main session lands.** Send it: stage, what it brings (measured), tests with exit codes, what was not run, order.
- **The hub is off limits for heavy work until the main session says otherwise:** no Cargo, one typecheck per session at most and only with 5 GB spare in `repo capacity status`, one test file at a time, niced; no `find`, `grep -r`, `rg`, `du` or `git status` over the whole repository, `~/.l`, `~/.cache`, `~/.local/share/semio`. At most three agents at a time per session. Prefer workers for everything that runs there.
- **Since 05:35: every heavy command on the hub goes through `hub-slot.py <session> <command...>`** (beside this file; two slots for all sessions, `status` shows the queue). Eleven at once made the replica daemon fall silent; its watchdog killed it, and scheduler and cache were down for four minutes.
- **Restoring files to live:** only after every reachable machine was compared for the path by checksum; a path that exists somewhere with other bytes stays out and its owner is told. An incoming version replaces an unpublished local file (then only in `lost/`).
- **Nobody publishes, approves or seals a native binary, on any machine, by any command** (also not as a side effect of a build, a stage or a test against the real store). The installed start program and both daemon binaries do not read the hold file; a published binary approves itself after 30 minutes and every machine takes it. Native builds only into a scratch folder, with the main session's word.
- The holds in `✋️holds/🔣️holds.json` (`native`, `fleet-host`, `worker-status`, `self-reinstall`; a macOS permission) are the user's switch. So are `SEMIO_READY=off` on g1-m01, the sync that is off on m06 (m03 and m10 are on again), and the retired m19. Do not edit, release or work around them. If a solution needs a new native binary, prepare it completely and say so.
- **Do not collect, rebaseline, resync or reset any worker,** and delete no set-aside or unpublished file: unpublished work lies on m02, m03, m08, m14 and others.
- No weaker checks, no wider authentication, no smaller memory guard to make a number look better. Say what is measured and what is inferred. "Not run" is a result.
