# Status and Development Speed — 2026-12-08 03:00

Supersedes `status-and-speed-2026-12-07.md`.

## Progress

| Area | State |
|---|---|
| Extension mechanism, inferences, 4 exhaustive extensions, editor preview | Done. Natively green. The extension descriptors were regenerated with the tool after the budget fix. |
| Native tests | Green: editor 200, panels, modes, wasm (two-peer), mutations 186, model, inferences, viewer, extensions 4×10, and TS/bun 16 files. Cad editor: fixed failures verified (panes 41/41, engagement 12/12). Two cad history-convergence laws predate this ticket. |
| Browser (installed Chrome, managed dev route) | 29 of 30 scenario files pass: panels, docs, place, steps, transfer, history, viewer, responsive, locale, tutorial-recording, remove-workshop-machine, drop-step, historyedit, world, machines-update, machines-import, machines-closed-glb, machines-concrete, machines-robotic, machines-metal (200 steps), reconnect, edited-roundtrip, viewer-copy, constraints (33), interactions (16), cancel-load (17), load-trace (5), role-cycle (29). |
| Open: `machines-all` | Fails at step 770 of 806 with `original metadata receiving scope refused`. The same steps pass on a fresh document, so the cause builds up over the session. A framework agent is fixing the root cause and adding a native regression test. |
| Open: preview latency | First ghost after about 3.3 s, about 1.6 s per later hover, which is far from interactive. An agent is profiling it with a native benchmark and fixing it. |
| Open: two-human Hub journey | Store-level convergence is proven (Rust 4, TS 4). The browser journey runs after the hub descriptor regeneration. |
| Running now | Descriptor regeneration after the "Metal Band Saw" rename (about 1 h), the receiving-scope fix, and the preview-latency fix. |

## Expected Finish

- Descriptors: about 1 h. Hub descriptor and two-human journey: 1–2 h after that.
- Receiving-scope and preview-latency fixes: 2–4 h each, including native tests. Each then needs one dev rebuild (about 1 h) and a re-run of `machines-all` and `constraints`.
- Realistic end-to-end close: 6–9 h, gated mostly by serial 1 h native rebuilds.

## Problems Faced and Fixed (this round)

Earlier rounds are in `status-and-speed-2026-12-07.md`.

- Extension descriptors could not be regenerated, because `workspace:components` reached 1573 projects against the default budget of 1000. A budget row was added and all four descriptors were regenerated with the tool.
- The catalog-json oracle workspace was not registered in the Cargo profile owners. It is registered now.
- The 512 KiB wire limit broke cad fixtures and tests. These are fixed: media-pricing limits, import notices, panes retire, an engagement child-edit, and two compile errors.
- Concurrent cargo lanes failed with ENOSPC on the 40 GiB Rust image. A disk reservation ledger was added: FIFO, learned per-class projection, and queued lanes protected from GC.
- The new ledger deadlocked itself: a nested `repo capacity run -- repo cargo` opened two rows, and the inner one waited on the outer. Nested commands now reuse the parent reservation through `SEMIO_DISK_RESERVATION`, with a regression test.
- `NativeBuildReserveShortfallV1` aborted roughly 1 h builds when free space dipped briefly (2042 vs 2048 MiB). A running pass now reclaims and waits, bounded and cancellable, and admission accounts for LTO temp output. Typecheck and tests (52) pass.
- Product defects found by Chrome and fixed:
  - The workpiece canvas collapsed to 150 px, or remounted to 300×150, when a placement status appeared. Fixed with a stable growing wrapper.
  - The machine id `bandSaw` and the label "Band Saw" were duplicated across metal and wood. Renamed to `metalBandSaw` / "Metal Band Saw".
- Scenario and runner defects were also fixed: the collapsed WORKSHOP section, stale fixtures, the warning-band bisect range, the reconnect preload, and the capacity join of identical command lines.

## Anticipated

- The receiving-scope fix touches shared framework turn budgets. Other plugins (cad, flow) may need re-testing.
- The preview fix may change render or event structure. Panels and modes tests and several Chrome scenarios need a re-run.
- The two-human Hub journey needs a Hub publication. Expect timing flakiness and Hub build cost.
- Every product fix costs one serial dev rebuild of about 1 h. Fixes are batched so that one rebuild verifies several.

## Resource Use

At 03:00: load 4.6 on 10 cores, memory 61 % free, 6 rustc running, Rust image 12 GiB free, host 34 GiB free.

- Three Sonnet agents run in parallel on non-overlapping work: browser and descriptors, framework receiving scope, and preview latency. Earlier phases ran up to 4 Sonnet agents and several Haiku agents.
- Native builds are still the bottleneck. One large hub component needs up to 8 GB of RAM and about 30 min of fat-LTO link, and the 40 GiB image caps concurrent lanes. More agents would mostly queue behind the same build slot, so non-build work (audits, scenario authoring, TS tooling fixes) runs in parallel instead.
- The fleet was not usable for this ticket, so native tools were the fallback, as allowed.

## Long-Term Speed Improvements

These are ranked by expected impact. Items 1–12 of the 12-07 file still apply.

1. **Prototype builds without fat LTO.** The dev/prototype route compiles `semio_hub_process_component` with fat LTO: about 30 min, about 8 GB RAM, and multi-GiB temp output, behind roughly 1 h rebuilds. Use thin or no LTO for prototype and dev and keep fat LTO for release. This is the single biggest local win.
2. **Fleet build offload with a shared content-addressed unit cache.** Each rebuild recompiled about 1000 units locally, with only about 300–600 reused.
3. **Hot-reloadable wasm for the editor.** Rebuild only the changed crate's wasm and keep the route up, instead of a full route restart for every product fix.
4. **Disk as a first-class resource.** Disk is now partly done: the ledger queues lanes and reserve shortfalls wait. Next, move idle lanes to their own shard images and migrate home-image lanes when quiet.
5. **Framework budgets derived from limits.** Per-turn decode and receiving budgets should derive from the configured wire and payload limits, not constants. One limit change (48→512 KiB) broke several distant places.
6. **Performance regression tests by default.** Each interactive feature (hover, drag, preview) gets a native count- and time-bound test, so latency defects surface in seconds, not in 1 h browser cycles.
7. **Fewer, shorter browser scenarios with fresh documents.** Long single-session scenarios (806 steps) mix product limits with test intent. Split them, and add a dedicated long-session soak scenario.
8. **Repo tool ergonomics:**
   - `repo run x describe` should accept arguments without `--`, or give an error that names the fix.
   - Multi `-p` should test every package.
   - `repo ./📜️script.ts test` should work outside `repo run`.
   - The snapshot should pick up `Cargo.toml` `[[test]]` edits without a 30-minute re-verify.
9. **Capacity transparency.** Expose the queue, its ledger and ETAs as one command (`repo capacity status`), so agents schedule around them instead of polling logs.
10. **Generated facets and fixtures from the schema**, plus generated scenario labels from the catalogs and terminology. Already noted on 12-07; this round's rename again needed scenario regeneration by hand.
