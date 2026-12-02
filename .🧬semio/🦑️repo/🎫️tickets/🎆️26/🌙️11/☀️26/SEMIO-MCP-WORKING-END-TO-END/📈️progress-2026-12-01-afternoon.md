# 📈️ Progress Report (2026-12-01 16:30)

Follows [📈️progress-2026-11-30-midday.md](📈️progress-2026-11-30-midday.md) and [📈️e2e-run-1.md](📈️e2e-run-1.md).

## Where the end-to-end path stands

| Step | State |
| --- | --- |
| Discovery, catalog, `context_resolve`, `capabilities_*`, `inference_list` | ✅ |
| `artifact_create s.note.note` with the fresh note guest | ✅ **10.7 s** (budget 210 s, was 226.6 s) |
| `artifact_open`, `artifact_validate`, `artifact_snapshot`, history and workspace resources, `conversation_reply` | ✅ |
| Actions, transactions, history undo/redo, cancel | 🔧 The flow fixture sent invalid input (`{"name":…}` to `framework.createAlternative`). It is fixed and needs a rerun. |
| `artifact_export` and repeated `artifact_validate` of a note | 🔧 The second validate no longer loads the document (code written, Rust not compiled). Export still stalls: the guest document load doesn't progress ([🔎️note-export-budget.md](🔎️note-export-budget.md)). |
| `artifact_create s.stdio.txt` | ⛔ The stdio component build can't finish on this host (memory, below) |
| `artifact_create s.gis.gismap` and the `inference_*` steps | ⛔ The GIS component model is missing; its build is queued after stdio |

## The blocker: host memory

- **Where the memory went.** `fseventsd`, owned by root, holds about 17 GB, most of it compressed. With swap above 11 GB and growing about 78 MB/s, the memory warden correctly cancels work. That includes other sessions' work and the replica daemon.
- **What fed it.** Three repo sources, all fixed in code:
  - The replica daemon's whole-repo recursive watch ([🔎️fseventsd-growth.md](🔎️fseventsd-growth.md)).
  - `semio-repo-watch` replaying hours of event history after every dropped-event storm ([🔎️fseventsd-growth-2.md](🔎️fseventsd-growth-2.md)).
  - The replica daemon's reload storm, 86 reloads each with a full 618k-file rescan ([🔎️replica-reload-storm.md](🔎️replica-reload-storm.md)).
- **Why it stays high.** `fseventsd` only gives the memory back when it restarts, and that needs root.

**User action needed:** run `sudo killall fseventsd` (macOS restarts it at once). The fleet store also stays skipped until the macOS network-volume consent prompt for `semio-store` is answered.

A queued build (stdio build 9) starts automatically once the warden has been calm for 2 minutes.

## Fixed since the midday report

| Problem | Fix | Write-up |
| --- | --- | --- |
| Synchronous and asynchronous opens on the NFS fleet store hung forever (macOS consent prompt) and held `main.lock` | A store gate with a 5 s settle covers every sync and async store touch, with a typed, bilingual skip | [🔎️slice-worker-hang.md](🔎️slice-worker-hang.md), [🔎️store-gate-everywhere.md](🔎️store-gate-everywhere.md), [🔎️actor-typegen-hang.md](🔎️actor-typegen-hang.md) |
| The staged launch was refused as an undeclared build selection after the mode suffix | Declared launches and staged targets now come from one source | [🔎️undeclared-staging-launch.md](🔎️undeclared-staging-launch.md) |
| A source path doubled past 256 characters during dep-info base selection | A base that re-enters itself is rejected | [🔎️doubled-provenance-path.md](🔎️doubled-provenance-path.md) |
| A stale `Cargo.lock` in the private capture failed 34-min builds | Treated as a concurrent edit and retried | [🔎️capture-lock-stale.md](🔎️capture-lock-stale.md) |
| `repo test-file` couldn't run graph tests (sandbox root too long) | Short host fallback when the checkout scratch root is too long | [🔎️test-sandbox-root.md](🔎️test-sandbox-root.md) |
| The graph registry loop was unbounded; a later bound broke the unpinned loader | One shared budget; the refusal in the pinned loader was removed | [🔎️graph-registry-loop-bound.md](🔎️graph-registry-loop-bound.md) |
| Non-member root files forgot every graph owner | Membership-scoped invalidation | [🔎️graph-membership-invalidation.md](🔎️graph-membership-invalidation.md) |
| Stale graph service generations held the "one read at a time" slot | Stale generations killed; the graph store reset to the current record format | (this report) |
| A minimal slice load bigger than the broker grant was refused | Run-alone admission, which survives capacity-wait expiry | [🔎️slice-run-alone.md](🔎️slice-run-alone.md) |
| The warden killed every graph worker because of an unowned, static compressed pile | It judges real pressure and our own growth | [🔎️warden-compressed-pressure.md](🔎️warden-compressed-pressure.md) |
| A registry row was stale after a crate rename (`xlsx-vocabulary` → `xlsx-base-vocabulary`) | Row fixed by hand | (this report) |
| `repo cache gc` evicted nothing | Dedupe place for dependency generations | [🔎️cache-gc-evicts-nothing.md](🔎️cache-gc-evicts-nothing.md) |

## Next, in order, as memory allows

1. Build the stdio component, then the GIS component.
2. Rebuild the MCP binary with the export telemetry, run [🐍️probe-export.py](🐍️probe-export.py), fix the guest load stall, and rebuild the note component.
3. Rerun [🧪️flow-e2e.jsonl](🧪️flow-e2e.jsonl) completely.
4. Clean up `🗑️generated` and close the ticket.

## Additional long-term proposals

1. **Daemons must not hot-reload on every edit in a live shared worktree.** Coalesce reloads and resume from saved state.
2. **File watchers subscribe narrowly.** Never a recursive root, never long FSEvents history replays.
3. **Memory policy judges real pressure.** Kernel level and owned growth, never unowned static pages.
4. **Tests are hermetic from host state.** Several pool tests read the real warden and stall on a loaded host.
5. **Every async await on shared or network storage is bounded and gated.**

## Update 2026-12-01 20:55

**Note-only flow** ([🧪️flow-note-actions.jsonl](🧪️flow-note-actions.jsonl)), 24 steps:
- **Passed:**
  - `capabilities_describe`, `context_resolve`
  - `artifact_create` (14.3 s), `artifact_open`, the first `artifact_validate`, `artifact_snapshot`
  - both resource reads, `capabilities_search`, `conversation_reply`
- **Failed:** every `action_prepare`, the later `artifact_validate`, and `artifact_export`, each with `BUDGET_EXCEEDED` after about 215 s. They share one root cause: loading a stored note into a guest instance never progresses.
  - The guest stall fix ([🔎️note-load-stall.md](🔎️note-load-stall.md)) makes the stall visible and typed within 30 s, naming the starved resource.
  - It needs a note component rebuild and a probe to name the starved axis.
- **Flow fixtures:** all `framework.createAlternative` and `framework.commitCheckpoint` inputs are now `{}`.

**Host.** No build or cargo test can finish here now. The warden is correctly at danger:
- kernel pressure warn, about 2.4 GB available
- swap over 11 GB and growing
- `fseventsd` at 18 GB

Fleet offload of `repo test-file` fell back to local, which the warden killed, probably because the fleet store is skipped pending the macOS consent prompt.

**Blocking user actions:**
1. Run `sudo killall fseventsd`.
2. Answer the macOS network-volume consent prompt for `semio-store`.

Once memory is free, the remaining work runs in order:
1. stdio build
2. GIS build
3. note rebuild
4. export probe
5. full `🧪️flow-e2e.jsonl`
