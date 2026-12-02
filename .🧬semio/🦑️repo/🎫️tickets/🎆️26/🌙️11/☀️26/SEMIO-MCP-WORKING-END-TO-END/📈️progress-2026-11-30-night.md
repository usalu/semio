# 📈️ Progress Report (2026-11-30 03:35)

Follows [📈️progress-2026-11-29-evening.md](📈️progress-2026-11-29-evening.md). The fixes and long-term proposals listed there still hold.

## Progress

| Step of the end-to-end path | State |
| --- | --- |
| Boot, initialize, discovery, plugin catalog, `context_resolve`, `capabilities_search`, `inference_list` | ✅ live in the real client |
| `artifact_create s.stdio.txt` | 🔧 new blocker found and being fixed (see below) |
| `artifact_create s.note.note` with a fresh guest | 🔧 the guest build restarted at 03:35 |
| Full flow (actions, transactions, history, jobs, export, inference) | ⏳ after stdio and note create |
| `remodel` descriptor | ⏸️ deferred to an idle graph service |

## New since the evening report

- **Probe 14 hit a new blocker.**
  - The stdio model build got past the custody and capacity fixes.
  - Since 01:08 every attempt (39 in total) has failed at once with "Cargo profile policy Source … changed since load; restart required".
  - The cause: the long-lived launcher loaded `🦀️profile/🧬️schema/🔣️.json` at start, then another agent edited the file. The launcher can never build again without a restart, which is a fundamental defect in a live-edited worktree.
  - A Sonnet agent is fixing it at the root, so on-demand builds run with the current implementation and need no restart. The write-up will be in `🔎️stale-profile-policy-launcher.md`.
- **Probe 14 stopped on purpose.** Its stale launcher could not recover, and it was holding back the note build.
- **The queued note build would never have started.** My wait loop matched its own command line (`pgrep -f probe-flow.py`). I killed it, and the note guest build now runs directly. Four stale watcher shells were killed with it.

## Expected finish

- Profile-policy fix: about 1 h. Then a fresh probe 15 for stdio create, which takes about 1 h when the build survives.
- Note guest build: about 2–3 h on this host. After it, I measure the 210 s create budget.
- Full flow and wrap-up: about 1–2 h after that.
- Realistically **2026-11-30 midday**. Every churn-induced or stale-implementation failure costs one more cycle.

## Anticipated

- More "changed since load" checks on other in-process paths. The fix covers the class, not this one file.
- Other agents editing files inside long builds' input closures. This is the same pattern as custody churn; snapshot builds (proposal 1 of the evening report) would remove it.
- The note create may still exceed 210 s.

## Resource use

- **Agents.**
  - Opus coordinates.
  - One Sonnet agent is on the stale-policy fix.
  - The note build runs as a plain process.
  - I hold off on more parallel builds on purpose: memory is the limit, and a second Rust build only queues on the warden.
- **CPU.** Load about 6.7 on 10 cores.
- **Memory.** About 3 GB free right now, better than in the evening. The note build gets it.
- **Fleet.** Used for tests. Rust model builds stay local.

## Additional long-term proposal

11. **No process-lifetime caches of live sources in long-lived servers.**
    - Every policy or schema a daemon or launcher reads should be either reloaded by digest on use or pinned for exactly one build.
    - It should never be imported once and then refused forever with "restart required".
    - A lint over JSON imports reached from server entry points would catch this at edit time.
