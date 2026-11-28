# Coordinator status, 2026-11-28 11:50 CET

## Goal checklist

| Item | State |
|---|---|
| EN 1990 physical replay | **Green.** sourcing-curation and the `test-support` cold-replay follow-ups are still queued. |
| EN 1995 unit ceiling | **Done.** |
| 5 signed components | Energy is compiling: all 930 units compiled, final not yet staged. Eurocode, Structural, Materials and Base follow. None is published on the content-addressed layout yet. |
| 15-route sweep | After the 5 components. |
| Main norm plugin workspace | inspector-forms, panels-inspection and the fixed-target rerun belong to a fresh agent. Not green yet. |
| Nested workspaces | din16798 **green** (197 tests). The rest are fixed statically and rerun one at a time with a framework compile gate. Not green yet. |
| Demo-case integrity | New shared law. en1998 green, TS law 2778/2778. The other workspaces run in the nested reruns. |

## Fixed since 01:35

- **Hub norm extensions:** energy and eurocode-materials hubs carved into 16 app crates. The energy units are declared on the carving list with their measured peaks.
- **Lean finals:** all 5 norm components link in the lean (no LTO) prototype row.
- **Forecast keyed by effective profile:** a lean final no longer inherits a thin-LTO peak, and the cold lean bound is 3,072 MiB.
- **Capacity grant format skew:** unknown-format rows are now counted, not blocking, with a regression test on every grant writer.
- **Broker:** admits units that fit the grant; SIGSTOPped units are not lost.
- **Warden:** correct victim, guaranteed resume.
- **Cache GC:**
  - A refusal no longer aborts the run.
  - Planned evictions are executed.
  - Active lanes no longer pin all their units.
  - New stale target-directory collector.
  - On-demand reclaim when a compile waits for image space. That freed 15.2 GiB inside the rust image, and the host now has 27 GiB free.
- **Framework re-export:** `semio-framework-job` re-exported a renamed `SPAWN_RETRY_PULLS`; it now exports the renamed spawn-refusal names.
- **JSON native-input cursor** forwards `maximum_items` to the receiver.
- **Nested workspaces fixed statically:**
  - Dependency gaps: macro dependencies in en1993, `semio-plugin` in din18599, `serde_json` in several.
  - Owner API drift: 97 sqlite call sites, bare-trait calls.
  - en1994 fatigue carve, plus its missed caller.
  - en1992 probe-crate removal.
  - Stale en1998 and vdi3805 tests.
  - The persisted-operation declaration in all norms.
  - `layout = derived` for 5 norms.
  - din16798: PMV, tie-break, history, scene performance 98 s to 0.11 s, unit entry.
- **Demo data:** dangling ids and no-op cases repaired in all 15 families.
- **en1991 diff:** carve in progress.

## Recurring blocker

Concurrent framework edits by other sessions broke builds 6 times in 24 h. Each cost a 30–90 min run. Mitigation: nested reruns now gate on a cheap `check --lib` of the affected framework crates.

## Expected finish (estimate)

About 8–12 h. Energy, then 4 components at about 1–1.5 h each, then the sweep. The nested reruns and the main workspace run in parallel, memory permitting. This assumes no new framework churn.
