# Norm end-to-end — coordinator status, December 5, 2026, 19:40 CET

## Progress

### Verified done
- **Full prototype cohort rebuilt from tonight's live tree.** All five components (norm, norm-energy, norm-eurocode, norm-eurocode-materials, norm-eurocode-structural) built and staged, exit 0, 1,824 units.
- **Browser route suite passes for all 15 standards in English and German** against that fresh cohort on an isolated port (6043). It is the new checked-in, schema-driven suite `✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes`. Per route it checks:
  - load, canvas geometry, and the picker round trip with three archive receipts;
  - panes, zero faults and failed requests, and no untranslated text in German;
  - the EN 1992 remedy Apply/Undo, inside batch 2.

  Its Python oracle agrees on all verdict rows. [browser-route-suite](browser-route-suite-2026-12-05.md), [locales](browser-route-locales-2026-12-05.md)
- **German UI gaps fixed in Norm sources.** Covered: viewport field titles, "Anhang"/"Nationaler Anhang" part names, the EN 1997 design-situation tokens, and the ISO 16757 outliner labels.
- **Energy release fixed.** The fat thin-LTO link needed 6 GiB plus a 2.4 GiB margin; the lean profile peaks at 1.56 GiB.
- **Selection by check id** replaces index-based selection across the schema in 5 formats, 15 editors, Outliner, Inspection and wire fixtures:
  - app-surface 48 tests and results-config 7 tests pass;
  - wire fixtures pass unchanged;
  - an absent id shows an explicit "not available" state.

  [selection-by-check-id](selection-by-check-id-2026-12-05.md)
- **EN 1991 catalogue parity (347 cases).** 694 of 694 results pass, and Rust and Python agree on all 347. That needed three real constant and physics fixes (Stefan-Boltzmann σ, g, silo mass) and a 48× faster oracle (268 s → 5.6 s; the same fix speeds every catalogue oracle). [en1991-catalogue](en1991-catalogue-oracle-speed-2026-12-05.md)
- **Python oracle host now fails loudly** when the locked environment is not synchronized. Before, it silently ran macOS python3 3.9 and reported "no oracle result", so parity was untested.
- **Oracle side of the `.feature` sweep:** DIN 4108, DIN 16798, DIN V 18599, ISO 16757, VDI 3805, EN 1990, EN 1991, EN 1992 (mutate, round-trip) and EN 1993 (3 cases). The shared oracle engine got fixes for ISO and VDI. [feature-tests](norm-feature-tests-2026-12-04.md)
- **Legacy acceptance cases:** 43 converted to the current contract.
  - DIN 4108 scene counts are filled; the other 12 are filling.
  - The law cases exposed real violations, now fixed:
    - 9 over-long paths;
    - the EN 1990 crate at 138% of its boundary;
    - the VDI 3805 handle paths;
    - English-only text in EN 1991/1992;
    - an EN 1998 remedy breach;
    - the NDP registry ids.

  [conversion](norm-legacy-case-conversion-2026-12-04.md), [structural laws](norm-laws-structural-2026-12-05.md), [content laws](norm-laws-content-2026-12-05.md)
- **EN 1999 web crippling.** The oracle stub was replaced by a real §6.1.7 formula (self-check exact), and the Rust test was added. The coefficient rows are null pending review, so the check reports "unverified basis". [en1999](en1999-web-crippling-2026-12-04.md)
- **Crate splits under the source boundary:**
  - pack-json and reactor-turn compile (reactor-turn exit 0);
  - live-editor, EN 1994, EN 1997, EN 1998 and EN 1991 (domain-named `rail-load-group-factors`) are split;
  - OS history companion: 57 tests pass;
  - repo-cli test companions: 19/19 pass.

### In flight
| Item | State | Expected |
|---|---|---|
| EN 1992 joint Apply/Undo probe | relaunched under a capacity grant; the warden had killed the ungranted browser | ~30–60 min |
| 6033 preview handoff to the new cohort | after the joint probe passes | ~1 h |
| 15 editor test workspaces (selection by id, 12 hex baselines) | EN 1990 running (~90 min); sequential | 6–12 h at current host speed |
| EN 1992 editor integration suite | bless rerun with the new write-back | 1–3 h |
| `.feature` sweep, EN 1991–1999 plus Rust subject side | sequential runner | several hours |
| Window native suite | 9/16 → test-level fixes, then the structural boxing of `OriginalReceivingPrimary` | many hours (framework-wide refactor) |
| 13 scene cases | fill queue | 2–4 h |
| Release cohort plus profile-independence | after the handoff | ~3 h |

Overall: the end-to-end user-facing path (build → serve → 15 routes × 2 locales) is green now. The remaining work is native and editor test depth plus the Window framework refactor. At this host's throughput I expect most items within ~12 h. The Window structural refactor is the long pole.

## Problems faced and fixed (infrastructure)

All the problems in this section were throughput killers on the 16 GiB host.

1. **Edit-health gate** waited up to 120 s on unrelated broken files from other machines. It is now scoped to each run's input closure. [edit-health](edit-health-scoped-gate-2026-12-04.md)
2. **Snapshot lanes were cloned whole** (179k files, 76–90 s): pins dropped on interrupt, history was reset by big batches, and lane choice ignored warm lanes. Now delta replay, crash-safe base advance, and 14–29 s. [lanes](snapshot-lane-delta-2026-12-04.md)
3. **Scheduler writer lock saturated by heartbeat polls** (108 ms holds, about every 100 ms). Polls are now lock-free (4 ms), plus a cancel/start race fix; 24/24 files pass. [scheduler](scheduler-writer-contention-2026-12-05.md)
4. **The per-agent cap of 2** serialized all of this session's ~10 agents. It is now work-conserving, and `SEMIO_AGENT` attribution was added.
5. **Foreign memory double-counted** (−8 GiB headroom with 6.7 GiB free), and head-of-line blocking. Fixed with single-source headroom plus bounded backfill. [capacity](capacity-foreign-and-backfill-2026-12-05.md)
6. **Queue time consumed execution deadlines** (`ResourceLoanDeadlineExhausted`). Fixed. [deadline](queue-wait-deadline-2026-12-05.md)
7. **Warden problems:**
   - it suspended the MCP servers and the repo graph service;
   - it suspend/resume thrashed (355 suspensions);
   - the graph service died, so every command hung in `source.inventory.imports`.

   Services are now protected, there is admission backpressure, and the graph service needs no grant. [warden](warden-victims-and-backpressure-2026-12-05.md)
8. **Orchestrator memory:** about 1.4 GB per `repo cargo` driver, because the 180k-file snapshot was held as JS objects. It is now a packed table (2–3× less); the reservation is down from 1536 to 1024 MB. [orchestrator](orchestrator-memory-2026-12-05.md)
9. **Disk headroom deadlock:**
   - a hard-coded 26 GiB lane minimum;
   - contaminated write history;
   - the watermark measured host free space for writes into preallocated images;
   - `cache gc` was itself memory-gated and crashed in graph recovery.

   All fixed. [disk](disk-headroom-and-maintenance-2026-12-05.md)
10. **Bless/golden regeneration was discarded** inside snapshots. Snapshot runs now write back atomically with conflict detection. [bless](bless-writeback-2026-12-05.md)
11. **Layering violations** (framework importing product policy and schemas) and tests writing into hard-coded ticket folders. Fixed. [layering](framework-product-layering-2026-12-05.md)
12. **Process mistakes on my side:**
    - one agent ran `rm -rf` on the shared `🗑️generated` folder;
    - I killed a process group that contained a live run.

    The rules are now in memory, and every brief forbids broad deletes.

## Resources
- **Agents:** 8–12 concurrent Sonnet agents plus Haiku auditors the whole time; each owns one stream.
- **CPU:** under-used (load 5–10 on 10 cores). Memory, not CPU, is the binding constraint: about 8–13 GB is consumed outside the build budget (the Claude app ~4.3 GB, the fleet worker, Bun services). Compiles admit about 1 unit at a time.
- **Policy:** each agent keeps at most one repo job and every heavy command runs under a capacity grant. Without that, the warden kills them.
- **Critical-path jobs** are prioritized with `repo scheduler prioritize`.
- **Fleet:** refused work all night (`no-idle-machine` / `fleet-store-full`), so everything ran natively.

Honest assessment: the host is saturated on memory, not idle. More agents would only add orchestration overhead.

## Anticipated risks
- The Window refactor touches about 300 users of `OriginalReceivingPrimary`. It needs one fast pass to avoid breaking the shared tree.
- Some disk pressure remains until the >32 GiB images are split ([plan](split-oversize-cache-images-plan-2026-12-05.md)). That requires a quiet host because all Rust caches go cold.
- The 38 NDP rows (EN 1991 fire load, α_A/α_n, EN 1993-1-9) are demoted to "unverified basis" until a reviewer double-keys them against the printed standard.
- `repo-cli` lib tests stay refused until its production split lands ([plan](repo-cli-test-split-2026-12-05.md)).

## Clean, long-term speed improvements (ranked by impact)
1. **One measured resource model end to end.** Admission, warden, disk headroom and scheduler should share one forecast with the same accounting:
   - host available minus own unrealized;
   - image-internal vs host-growing writes;
   - service vs compile classes.

   Most lost hours tonight came from four subsystems disagreeing. Add a single status view that names the binding constraint per queued job.
2. **Shrink orchestration overhead.** Per-command drivers (bun) cost 0.3–1.4 GB each. Move snapshot capture, inventory and admission into the long-lived per-host service (the graph service already exists). Commands then become thin clients that are cheap to queue.
3. **Persistent incremental source index plus delta snapshots** (now partly done). Make the edit-health scope, snapshot inventory and test-input roster one shared, incrementally updated index, so a named test never scans 180k files.
4. **Split the cache images to ≤32 GiB** and keep them that way. Make image sizing a policy with gc that returns space to the host.
5. **Per-crate source boundary as a CI law** with an audit that fails early in edit time, not at build admission. Auto-suggest companion-crate splits. The test-closure split pattern (companion crates, explicit seams) should be generated, not hand-written.
6. **Oracle runs in-process and cached.** The per-row subprocess cost made the oracle 48× slower. Keep one warm oracle host per standard, and fail loudly on missing environments (done).
7. **Make the fleet actually usable for this host class.** Workers with ≥8 GB free plus artifact reuse would move the memory-bound compiles off a 16 GiB laptop. Fall back natively instantly, but surface why a worker was excluded.
8. **Agent ergonomics.**
   - Give each sub-agent its own `SEMIO_AGENT` automatically (fair share, separate service slots).
   - A `repo` capability tells agents "wrap heavy direct commands in a grant"; ideally `bun`/`python` test runners always go through `repo` so this cannot be forgotten.
   - Shared `🗑️generated` folders should be per-agent subfolders.
   - Long builds should emit one structured progress/verdict file that agents can monitor instead of tailing logs.
9. **Selection and other cross-window references by stable identity** (done for checks). Audit other index-based cross-window state, which is fragile across producer/consumer ordering.
10. **Fewer, larger, warm jobs.** Batch per-standard editor tests into one cargo invocation per artifact workspace family, or unify the 15 artifact workspaces into one workspace with features. That shares one dependency build instead of 15 cold ones.
