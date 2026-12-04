# 📈️ Progress Report (2026-12-03 02:50)

Follows [📈️progress-2026-12-02-afternoon.md](📈️progress-2026-12-02-afternoon.md).

## Progress

| Step | State |
| --- | --- |
| Discovery, catalog, `context_resolve`, `capabilities_*`, `inference_list`; note create, open, first validate, snapshot, history and workspace resources; `conversation_reply` | ✅ |
| stdio component build | ✅ built (1186 units, 0 failures) |
| `artifact_create s.stdio.txt` | 🔧 `txt` moved to the new `stdio-text` plugin. The catalog regeneration (attempt 5) is in the graph read. Attempts 1–4 hit churn, an unmapped import in a peer's new file (fixed), a phantom slice slot (fixed) and a transient broken import. |
| Note actions, export and repeated validate (the guest load stall fix) | 🔧 Note rebuild 17 is queued after the catalog. Builds 13–16 hit, in turn: the parent grant (fixed), a Cargo-close `ReferenceError` (fixed by a peer), the orphaned grant (fixed), the phantom slice slot (fixed) and the scheduler lock 30 s timeout (open). |
| GIS component and inference | ⏳ after note |

## Fixed since the afternoon report

| Problem | Fix | Write-up |
| --- | --- | --- |
| A component pass refused when its need exceeded the parent grant | Run alone with the rest of the grant after the bounded wait | [🔎️component-pass-parent-grant.md](🔎️component-pass-parent-grant.md) |
| The run-alone wait was unbounded and silent | 10 min bound, progress in English and German every 60 s; no starvation | [🔎️note-build-silent-wait.md](🔎️note-build-silent-wait.md) |
| An orphaned `repo run` held a 5.4 GB grant for 5 h (Nx pipes kept by a dead tree) | Pipe-linger close after 15 s; idle grants charged at observed size; orphaned grants shown in status and doctor | [🔎️orphaned-grants.md](🔎️orphaned-grants.md) |
| The slice pool kept a slot busy for a dead worker, so every graph read waited | Pid liveness watchdog; bounded exit drain and terminate | [🔎️slice-slot-leak.md](🔎️slice-slot-leak.md) |
| A peer's new file imported a package specifier the registry does not map | Relative import | (this report) |

## Expected finish

Each step costs 1–4 h on this host, and so far nearly every build has hit a new infrastructure defect.

1. Catalog with `stdio-text`, then a stdio probe. The `stdio-text` model builds on demand: about 2–3 h.
2. Note rebuild 17, then the note probe naming the starved axis, the fix and a rebuild: about 3–5 h.
3. GIS build: about 2 h.
4. Full e2e flow and wrap-up: about 1 h.

Realistic estimate: **2026-12-03 afternoon to evening**.

## Anticipated

- The scheduler lock 30 s timeout (`Internal error: scheduler lock not acquired within 30s`). I'll fix it once no graph read is in flight, because any build-code edit restarts the reads.
- Older host-capacity test failures after the idle-grant change still need isolating (`🎚️elastic-reservation` 790 vs 786 MB, `🧾️grant-record`).
- More peers' in-flight edits breaking builds: transient broken imports and stale registry rows.

## Resource use

- **Agents.** Opus coordinates. Five Sonnet agents since the last report, one root cause each. They ran one at a time, because every build-code edit restarts the graph reads.
- **CPU.** Load about 4 on 10 cores.
- **Memory.** About 4 GB available, which allows one graph read at a time.
- **Disk.** 72 GiB free.
- **Fleet.** Compile offload works. The fleet store is still skipped pending the macOS consent.
- **Bottleneck.** A single graph slice worker per host, shared with another Claude session.

## Long-term proposals

These add to the earlier reports.

1. **Edits must not restart in-flight work.** Graph reads and builds should pin the implementation they started with. Today every edit to graph or build code by anyone restarts every running read. That is the single biggest time sink: about 40 % of tonight's wall time.
2. **No grant, slot or lease without a liveness owner.** Every reservation should carry the pid of the work it funds. It is reclaimed within seconds when that pid dies, and shrunk to observed use when idle.
3. **Every lock wait is a queue with progress, not a 30 s timeout.** That covers the scheduler lock and the capacity waits.
4. **Peer edits are validated before they land in the shared tree.** Broken imports, unmapped specifiers and stale registry rows each cost a multi-hour build here. A pre-save check (`repo check <file>`: import resolution, registry ownership) would catch them in seconds.
5. **A fleet graph service.** The single slice worker per laptop, shared by all sessions, is the bottleneck; a big machine should seal and serve the graph.
