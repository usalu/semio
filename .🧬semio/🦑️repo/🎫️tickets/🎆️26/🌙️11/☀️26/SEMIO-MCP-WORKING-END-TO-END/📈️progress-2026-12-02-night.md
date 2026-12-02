# 📈️ Progress Report (2026-12-02 02:25)

Follows [📈️progress-2026-12-01-afternoon.md](📈️progress-2026-12-01-afternoon.md).

## Progress

| Step of the end-to-end path | State |
| --- | --- |
| Discovery, catalog, `context_resolve`, `capabilities_*`, `inference_list` | ✅ |
| `artifact_create s.note.note` with the fresh guest | ✅ 10.7–14.3 s (budget 210 s) |
| `artifact_open`, first `artifact_validate`, `artifact_snapshot`, history and workspace resources, `conversation_reply` | ✅ |
| `action_prepare` and everything after it (invoke, undo/redo, transactions, cancel), `artifact_export`, repeated validate | 🔧 One root cause: loading a stored note into a guest never progresses. The guest fix now makes a stall typed within 30 s and names the starved resource ([🔎️note-load-stall.md](🔎️note-load-stall.md)). A note rebuild and a probe will show the exact axis. |
| `artifact_create s.stdio.txt` | 🔧 stdio build 9 is reading the graph (1326 of 1344 owners). The storage refusal is fixed for the next native step. |
| `artifact_create s.gis.gismap` and the `inference_*` steps | ⏳ GIS build after stdio |

## Since the afternoon report

- **Memory released.** The user restarted `fseventsd` (`sudo killall fseventsd`), which freed about 21 GB. Graph reads now progress.
- **The fixes that make this hold:**
  - the replica watch is scoped per top-level directory ([🔎️fseventsd-growth.md](🔎️fseventsd-growth.md));
  - `semio-repo-watch` no longer replays hours of FSEvents history ([🔎️fseventsd-growth-2.md](🔎️fseventsd-growth-2.md));
  - the replica daemon reload storm is coalesced and the daemon resumes from a checkpoint ([🔎️replica-reload-storm.md](🔎️replica-reload-storm.md));
  - the warden judges real pressure, not unowned static compressed pages ([🔎️warden-compressed-pressure.md](🔎️warden-compressed-pressure.md)).
- **Slice memory, two rounds** ([🔎️slice-memory.md](🔎️slice-memory.md)):
  - the row pool is hash-keyed (2125 → 1144 B/row);
  - sealed admission is lazy (−111 MB per 6 owners);
  - memo observations are packed (957 → 39 B/row, about 0.9 GB to about 50 MB at stdio scale);
  - the witness table lives per load;
  - the machine-local memo is keyed by directory;
  - the registry is cloned once.
  The first owner now costs 300 MB instead of 400 MB.
- **Run-alone survives capacity-wait expiry** ([🔎️slice-run-alone.md](🔎️slice-run-alone.md)).
- **Native storage refusal** ([🔎️native-storage-refused.md](🔎️native-storage-refused.md)):
  - unmeasured units use the median per kind instead of p95, so the stdio estimate is no longer inflated to 28 GB;
  - the Rust image maximum rose from 32 to 64 GiB;
  - every component build grows the image and retries.
- **A stale build-owner registry row after a crate rename** was fixed by hand (`xlsx-vocabulary` → `xlsx-base-vocabulary`).
- **The stuck-load guest fault is now typed and names its phase** ([🔎️note-load-stall.md](🔎️note-load-stall.md)).

## Expected finish

1. stdio component: about 1–2 h (native compile of about 1100 units).
2. GIS component: about 1–2 h.
3. Note rebuild with the stall fix, then a probe that names the starved axis, the axis fix and a second note rebuild: about 3–5 h.
4. Full [🧪️flow-e2e.jsonl](🧪️flow-e2e.jsonl) and wrap-up: about 1 h.

Realistic estimate: **2026-12-02 midday to afternoon**, provided memory stays released and no new churn-induced failure appears.

## Anticipated

- The starved axis in the note load may need a grant or policy change in the framework runtime, which means a further note rebuild.
- About a dozen graph tests fail that the second memory agent could not baseline. They need a check against HEAD on a calm host.
- Other agents keep editing graph and build code. Each implementation edit restarts graph reads (memo kept).

## Resource use

- **Agents:**
  - Opus coordinates.
  - Since the afternoon report, 8 Sonnet agents ran on disjoint root causes: fseventsd ×2, reload storm, warden, run-alone ×2, slice memory ×2 and native storage. 1 more ran the note-load stall.
  - More agents in the graph and build implementation would restart the reads they wait on, so I run them one root cause at a time.
- **Memory:** the binding limit until the user restarted fseventsd. Now one graph read plus one native build at a time.
- **CPU:** load 4–8 on 10 cores.
- **Disk:** 76 GiB free.
- **Fleet:** offload fell back to local, because the fleet store is skipped pending the macOS network-volume consent prompt.

## Long-term proposals

These add to the earlier reports' lists.

1. **Hermetic tests.** Several pool and graph tests read the real host warden or real paths. They stall or fail on a loaded host and cannot be baselined. Inject host state everywhere.
2. **Measured, not worst-case, resource predictions.** Use medians per kind with learned corrections for memory, disk and time. Pessimistic quantiles multiplied across thousands of units refuse work needlessly.
3. **Grow-or-wait, never refuse, when the host has room.** Every gate (capacity, storage, slice) must have a grow path and an alone path before refusing.
4. **One FSEvents subscription per daemon, scoped narrowly, never replaying history.** Add a lint for `fs.watch` recursive on roots.
5. **Typed, bounded progress everywhere.** Every loop or wait (guest load ladder, admission waits, store opens) reports its phase and starved resource, with a deadline. This alone would have saved most of the diagnosis time in this ticket.
6. **A fleet graph service.** One well-provisioned machine seals the graph per revision. Laptops fetch it instead of reading 1344 owners.
7. **Registry consistency is enforced at edit time.** A crate rename must update `📋️build-owners.json` in the same change; a check would catch the stale row before any build hits it.
8. **Ticket-level e2e target.** Make the probe flows (`🧪️flow-*.jsonl` plus `🐍️probe-flow.py`) a checked-in `os-mcp:e2e` target, so any agent proves the path with one command.
