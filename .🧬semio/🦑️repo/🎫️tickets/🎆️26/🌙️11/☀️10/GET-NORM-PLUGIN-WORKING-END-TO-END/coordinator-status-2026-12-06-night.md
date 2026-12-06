# Norm end-to-end — coordinator status, December 6, 2026, 02:45 CET

This supersedes [coordinator-status-2026-12-05-evening](coordinator-status-2026-12-05-evening.md) for anything that changed since then.

## Progress

### Verified end to end
- **Live preview.** http://127.0.0.1:6033 serves the new prototype cohort built from tonight's tree.
  - All 45 served artifacts are hash-verified.
  - A smoke run against 6033 itself passed: din4108 and en1992, en and de, 7 pass and 0 fail.
- **Prototype cohort, all 15 standards.** The checked-in browser-route suite passes in en and de: load, geometry, picker and archive receipts, panes, zero faults, and no untranslated strings.
- **EN 1992 joint Apply/Undo with selection by check id.** Utilisation goes 1468% → 97% → 1468%. [preview](preview-and-energy-release-2026-12-04.md)
- **Python oracle side of the `.feature` acceptance suite.** 3088 of 3099 scenarios pass in-process across 79 cases. The rest were 3 EN 1997 bishop3d rows; the expectations were stale and are now fixed by hand calculation. [feature tests](norm-feature-tests-2026-12-04.md)
  - EN 1991 catalogue reaches full parity on the real host: 694/694, Rust = Python on all 347.
  - EN 1992 check-outcome is 251/251. The stale `pass` expectations became `unverifiedBasis`, because the cited NDP rows lack third-party evidence. An independent oracle was added for the EN 1992-2/-3 bridge-fatigue and liquid-crack checks.
- **Real formula bugs fixed by hand derivation.** [numeric](numeric-discrepancies-2026-12-06.md)
  - EN 1993-1-8 §4.5: the weld transverse force ignored the ultimate tension.
  - EN 1999: the fire utilisation sum exceeded the ceiling.
  - Earlier: EN 1991 used the wrong σ and g constants.
- **Selection by check id**, replacing index-based selection everywhere.
  - App-surface 48/48 and results-config 7/7 pass.
  - EN 1990 editor passes (33 unit and 51 more tests), with the pinned wire bytes confirmed.
  - The inspection panel test in 13 editors was updated to the explicit "not available" state.

### In flight (and why it is slow)
| Item | State | Expected |
|---|---|---|
| Release cohort build, 15-route suite, joint probe, profile independence | The snapshot capture is prioritized. The chain (build, suite, independence) is armed and runs unattended. | 4–6 h, host-bound |
| 14 remaining editor workspaces | Two parallel workers plus a retry list. Several runs failed only on other machines' in-flight framework edits (E0432, E0063) or on tests started before a fix, and are being rerun from the fixed tree. | 6–12 h |
| Rust subject side of the `.feature` sweep (127 cases) | Two lanes, per-file. Each needs a cold Rust build. | ~1 day at current throughput |
| Window native suite | 11/16. The layout audit is now running; then the structural boxing of `OriginalReceivingPrimary`, a framework-wide refactor. | long pole, 12 h+ |
| Scene cases (13) | DIN 4108 and DIN V 18599 are filled; the rest are filling, with a pass-2 rerun. | 4–8 h |
| EN 1992 editor integration and asset regeneration | Waiting to run via the new bless write-back. | 2–4 h |
| `repo-cli` Rust compile | Broken by in-flight capacity-ledger API changes (`from_grant`, `admit_record`). A dedicated agent is fixing it. | 1–3 h |

## Problems fixed since the last status
1. **Disk headroom deadlock.**
   - The watermark gated writes that go into preallocated images.
   - A hard-coded 26 GiB lane minimum and contaminated write history.
   - `cache gc` was memory-gated and crashed in graph recovery.
   - Leftover native-receiver shells required manual removal.

   All are fixed, and `cache gc` is a maintenance class now. [disk](disk-headroom-and-maintenance-2026-12-05.md)
2. **Graph service.** The warden killed the graph service, and its stuck old generation blocked everything in `source.inventory.imports`. The graph service is now a protected service that needs no grant.
3. **Head-of-line blocking and foreign memory counted twice.** Fixed. Interactive services are admitted ahead of batch work, which was the cause of a 12-minute preview outage. [capacity](capacity-foreign-and-backfill-2026-12-05.md)
4. **One service per owner.**
   - The preview handoff and the test server both deadlocked on it.
   - `SEMIO_AGENT` was overridden by an inherited `SEMIO_AGENT_SESSION`. Explicit agent identity now wins (TypeScript green; the Rust side is pending the compile fix).
5. **Slice-planning memory.** Planning a graph slice requested 6 GB, learned from whole-workspace reads, so `repo run <project>:test` never got a verdict. It is now a kind-scoped estimate with a 4 GB prior. [graph slice](graph-slice-memory-2026-12-05.md)
6. **Lockfile drift.** The snapshot lock went stale behind live manifests, and the build exited 75 only after a ~6000 s grant wait, losing its queue place.
   - Locks are now settled inside the snapshot at capture.
   - A snapshot run no longer mutates the live lockfile.
   - Requests carry `--queued-since` to keep their place.

   [lock drift](snapshot-lock-drift-2026-12-06.md)
7. **Bless/golden output was discarded** inside snapshots. It now has an atomic, conflict-checked write-back to the live tree. [bless](bless-writeback-2026-12-05.md)
8. **Host-capacity suites.** 115 files and 765 tests are green after many concurrent edits. Grant format 4 requires `startMs`, and format-3 rows are read the same way. [green](host-capacity-green-2026-12-05.md)
9. **Pre-existing failures elsewhere fixed:**
   - wgpu owner closure and stale fixtures;
   - strip-only TypeScript;
   - retirement test;
   - framework→product layering in host-capacity sampling and the kernel locale suite.

   [prefail](prefailing-tests-2026-12-05.md), [layering](framework-product-layering-2026-12-05.md)
10. **My own operational mistakes**, now corrected:
    - prioritising the wrong job;
    - a `--queued-since` probe that hung the release script for 30 min (killed, probe removed);
    - starting runs before a dependent fix landed.

## Resources
- **Agents.** 10–14 concurrent Sonnet agents plus Haiku auditors, each owning one stream with one or two jobs. Critical-path jobs are lifted with `repo scheduler prioritize`. Sub-agents use distinct `SEMIO_AGENT` identities for fair share.
- **Binding constraint: memory, not CPU.** Load runs 5–10 on 10 cores; 57 MB spare above the floor right now; 8 GB of swap. About 4–5 GB goes to the Claude app, and 1–1.5 GB to each cargo orchestrator.
- **More agents would not speed things up.** Every extra queued job adds orchestration memory, so the host is saturated, not idle.
- **Fleet.** Refused work all night (no idle machine or store full), so everything ran natively.

## Anticipated risks
- **Concurrent framework edits on other machines** keep breaking shared crates for a while (E0432, E0063, `from_grant`). Reruns absorb this, but each costs a cold build.
- **Window structural refactor.** About 300 users of `OriginalReceivingPrimary` must change in one fast pass.
- **NDP rows flagged unverified.** 38 rows were demoted to "unverified basis", and γ_Mf = 1.35 (EN 1999 DE) is registered unverified. They need a human to double-key them against the printed national annexes.
- **The release profile-independence check** may fail on prototype descriptor freshness. Then rebuild the prototype descriptors from the same snapshot.

## Clean, long-term speed improvements (ranked; the first four are the highest leverage)
1. **One resource model, one owner.** Admission, warden, disk watermark, scheduler slots and graph-plan estimates still disagree. That caused tonight's deadlocks:
   - service vs compile slots;
   - format-3 rows;
   - host vs image writes;
   - a 6 GB slice prior;
   - interactive behind batch.

   Collapse them into one schema-driven ledger with one forecast, and one status line per queued job naming its binding constraint.
2. **Persistent per-host services instead of per-command drivers.** Each `repo cargo` driver costs 1–1.5 GB just to coordinate. Move snapshot capture, inventory, admission and graph slices into the existing graph service, so commands become thin clients. That roughly doubles concurrent compile units on 16 GB hosts.
3. **One workspace for all Norm artifacts.** The 15 standard workspaces each rebuild a cold dependency closure, at 60–90 min per editor test. One workspace with per-standard features shares one build and turns 15 cold builds into one warm one.
4. **Immutable, self-consistent snapshots plus cheap validation first.** Lock settlement in the lane (done), fail fast before expensive grants (done), and retries that keep queue position (done in TypeScript; Rust pending). Next: a content-addressed snapshot of the whole tree, updated incrementally from the replica journal, so capture costs about nothing.
5. **Oracle fast path as a first-class test lane.** The in-process oracle pass covers 3100 scenarios in under 10 min, versus about a day for the Rust lanes. Make it a supported `repo test` facet that runs on every edit, and keep Rust parity as the slower confirming lane.
6. **Agent ergonomics:**
   - give sub-agents distinct `SEMIO_AGENT` automatically;
   - forbid broad deletes in shared ticket folders (per-agent subfolders);
   - provide a standard "long job" wrapper that emits one structured verdict file and keeps a watcher alive;
   - add a script-edit guard (atomic replace) for running scripts.
7. **Framework edit hygiene across machines.** Gate cross-crate API changes behind a compile check of direct dependents before they replicate. For example, the replica supervisor could hold a Rust edit whose crate no longer type-checks against its callers for N seconds and surface it. That stops the E0432/E0063 breakage other machines hit.
8. **Fleet workers that fit memory-heavy links** (≥ 8 GB free), with artifact reuse. That gets the 4 GB final links and orchestration off 16 GB laptops entirely.
9. **Stable identities across windows** (done for checks). Audit the remaining index-based cross-window references.
10. **Bounded budgets on every long step.** Each long step needs a timeout plus progress, and a clear "no verdict" classification. The 6 h of silent "no verdict" in the sweep would then have been caught in minutes.
