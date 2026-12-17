# Draw Plugin End to End: Status and Speed-Up Report (2026-12-14 17:00)

## Progress

| Area | State |
|---|---|
| Draw TS unit and corpus tests | 95/95 green |
| Cross-plugin TS tests | 48/48 green |
| Rust `drawing-read`, editor, and interaction tests | green, including the new paste-after-cut-undo regression test |
| Browser acceptance (`🟦️.mjs`) | 13/13 in en and de |
| Journey layers-arrange (rebuilt wasm h14) | exit 0 in en and de |
| Journey io-viewer (h14) | exit 0 in en and de |
| Attestation and viewer journey (h14) | exit 0 |
| Journey tools-keyboard (h14) | **21/26 in en and de**. Three root bugs remain (see below). |
| Full matrix (h14) | admitted at 16:54 after about 90 min in the memory queue; running |

### Remaining Bugs (Fix Agent Dispatched)

1. **Escape on a pen draft commits instead of cancelling.** The layer count goes 8→9.
2. **Inspection simplify is not undoable as one edit.** The geometry changes, but undo does not restore it.
3. **Latest-wins command admission cancels discrete commands.** It cancels `deleteSelection`, a gesture `pointerUp` and the moves before it. The undo and redo failures follow from this. Discrete commands must never be coalesced.

### Expected Finish

- **If the fixes are TS-only:** about 2–3 h. That covers the fix, the unit and corpus tests, the en/de journey rerun on reload, the typecheck, and closing the ticket.
- **If a Rust/wasm rebuild is needed:** about 8–12 h. One component build needs a 4.2 GB grant, and each pipeline step took 1–1.5 h of wall time on this 16 GB machine, most of it spent waiting in the memory queue.

## Problems Hit and Fixed (Today)

- **Disk:** free space fell to 1.4 GiB, then 6.5 GiB. I ran gc, removed stale `st-agent-*` lanes and cleared old caches; 34 GiB is free now.
- **Lease image:** EILSEQ corruption. I detached it, ran fsck and remounted it.
- **Lease transaction:** a resource file was missing. The fix materializes it, with tests.
- **Light exec:** `uv run` blocked on capacity. It is now `lightExempt`.
- **Directory modes:** directories were flipped to mode 0666, which broke snapshots and manifests. The replica now has `ensureDirectoryV1` and `repair_directory`, the snapshot inventory reports unreadable paths explicitly, and identity uses max(mtime, ctime).
- **Stale `repo` binary:** three compile breaks blocked the self-reinstall. All three are fixed, including cache-gc `hostTotalBytes` and its en/de text.
- **Capacity gate:** requests that can never be satisfied waited forever. The gate now refuses them after 15 s, with a test.
- **Cache-gc:** stage overlays had no retention. I added areas, a retention module and a hermetic disk-recovery test.
- **Draw:**
  - schema `DrawingImageAsset` conditional
  - SVG xlink href
  - resumable and cancellable SVG path cursor (TS and Rust twins, scanner corpus)
  - turn-capacity admission in the SVG deserializer
  - double paste: keyboard claim protocol (ShellHost TS and wgpu twin, corpus `⌨️keyboard-claim`)
  - `appBindsChordV1` for Escape
  - inspector simplify patch
  - clipboard tests

## What I Anticipate

- Bug 3 is in the framework's interactive-job admission. Its fix touches shared code other plugins use, so the cross-plugin tests must be rerun.
- The de layers-arrange step 33 (Backspace delete, then undo) flaked once. It probably has the same root cause as bug 3.
- The failing test `notice::tests::waiting_lines_equal_the_retired_ts_client_in_both_languages` in `capacity-run-admission` is still open and unrelated to draw.

## Resource Use, Honestly

- The machine has 10 cores and 16 GB of RAM. The load average is about 2.5, so **CPU is underused. Memory is the binding constraint.**
- The capacity gate admits a heavy job only with about 1.5 GB to spare, after:
  - the 3.3 GB floor;
  - the 1.8 GB light-lane reserve;
  - charges for compressed memory and swap;
  - reservations that are not yet resident.
- One long-lived grant (the dev server, 1500 MB reserved, about 935 MB observed) has held its reservation for 11.7 h.
- As a result, the h14 pipeline (05:10 → now) spent most of its time queued, not computing.
- Agents run in parallel (Sonnet for fixes, Haiku for typecheck and audits), but every heavy step serializes on the same memory gate.
- I did not offload to the fleet. Fleet runners exist for typecheck, test-file, doctor and graph, but not for the wasm component build or the browser matrix.

## Clean Long-Term Speed-Ups (Ranked by Impact)

1. **Carve the 177 MB draw wasm component.** The warden already flags `semio_draw_member_decode` (1544 MB peak, over its 1536 MB ceiling). Split it along the domain taxonomy into smaller units that are cached separately. Smaller units cut build memory below the gate threshold, so builds run in parallel instead of queuing. This is the biggest single lever.
2. **Content-addressed shared component cache across the fleet.** Key it by the semantic hash (the receipt already has `semantic`). Build a wasm once on any machine and download it everywhere else. Today each machine rebuilds a 4 GB job.
3. **Fleet-offload heavy builds and the browser matrix.** Add `fleet_run_component` and `fleet_run_journeys`, and shard the matrix across machines by journey × language. Eight serial 1.5 h steps become one parallel step.
4. **Adaptive capacity reservations.**
   - Long-running grants should shrink their reservation to the observed peak plus a margin after a warm-up.
   - The floor and the light-lane keep should scale with the real pressure signal instead of fixed amounts.
   - Report head-of-line blocking, and let small heavy jobs backfill around a big queued one.
5. **One sanctioned end-to-end command.** For example, `repo e2e draw --journeys … --lang en,de`, which reuses one warm served instance and reloads it for TS-only changes. It would replace the ad-hoc ticket scripts (`pipeline-31.sh`, `journeys-30.sh`, `serve-draw-native.sh`) that every agent re-invents.
6. **A sanctioned focused Rust test lane.** For example, `repo test rust --crate X --filter Y --private-target`, with a grant. Agents currently hand-roll the plain-rustc fallback to get around the wrapper. Make the fast path the official path.
7. **Push assertions down the test pyramid.** Most journey checks (cancel semantics, undo granularity, command admission) are domain logic. Express them as language-agnostic corpus tests that run headless against the TS and Rust cores in seconds. Keep browser journeys as thin smoke tests. All three remaining bugs could have been caught headless.
8. **Deterministic journeys.** Wait on event-sourced acknowledgements (command accepted, committed, undone) instead of timing. This removes flakes such as de step 33 and makes failures diagnosable.
9. **Infrastructure self-healing.**
   - Auto-repair lease images on EILSEQ.
   - Keep the last good `repo` binary when a self-reinstall fails to compile.
   - Find and guard the source of the 0666 directory flips.
   - Add a disk-watermark reclaim that does not fail; 8 of 18 reclaims failed.
10. **An agent digest command.** A single `repo status --agent` listing queued and running grants, blockers, disk, stale lanes and broken builds. It saves every agent the same ten diagnostic commands.
11. **Cut memory overhead outside the build.** The git fsmonitor daemon uses 1.2 GB on a machine where git is read-only for agents. A lighter watcher, or none, returns that memory to the gate.
