# Prior Puzzle Performance Findings (Haiku audit, 2026-12-08)

`B` = `.🧬semio/🦑️repo/🎫️tickets/🎆️26`. These are mostly host-turn and Store-unit costs; UI millisecond timings live in older June/July tickets (PUZZLE2D-ZOOM-PERFORMANCE, PUZZLE-2D-DESELECT-PERFORMANCE, PUZZLE2D-NODE-SELECTION-LATENCY, OPTIMIZE-PUZZLE-3D-FILL-SLIDER-PERFORMANCE, FIX-PUZZLE-3D-FILL-OPTIONS-LAG, PUZZLE-3D-MARQUEE-PREVIEW-PERF, FIX-PUZZLE-2D-FILL-FREEZE-ON-START).

## Top open problems (ranked)

1. **3D mutation publication turns:** 14 for translate, 16 to 17 for delete, against a ceiling of 8.
   - Law: `🔬️mutation-latency` (B54, `LADDER_TURN_CEILING=8`).
   - Code: the Store bundle (`apply.fold`, `ITEM_CLOSE_RUN_STEPS`), `publish_mounted_typed_operation_unit`, and the 64-item `INTERACTIVE_COMPONENT` grant.
   - Sources: `🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END/ui-3d-latency.md`, `🌙️11/☀️04/ALL-PUZZLE-ARTIFACT-EDITORS-END-TO-END/l53-mutation-latency-batching.md`.
   - Conflicting evidence: `3d-lease-item-bound-2026-12-01.md` reported the 8-turn law passing, so this needs a recheck on the current tree.
2. **Store units outside the receiving run:** about 674 for translate and 769 for delete, unexplained (l53).
3. **O(document) retained clone on import and boot:** 500 KB copied at turn 27, and 9.9 MB of boot capacity (`l35-3d-import-vortex-settlement.md`).
4. **Idle and zero-progress lease steps:** `CancellationLeaseParts::token_step` (`3d-latency-idle-review-2026-12-01.md`).
5. **Import ingress allocates the full field length as one `Vec<u8>`,** and the final page stalls at 8 or more nodes over 2 or more pages (`large-import-ingress-audit-2026-12-02.md`).
6. **The 3D import wire budget refuses a 145 KB import** (`l29-3d-results.md`, `l17b-3d-commands.md`).
7. **Browser wasm bundle size and build peak:** the old package was 92.9 MB, and the build peak reached 6.5 GiB before wasm-bindgen was SIGKILLed (`🌙️12/☀️05/PUZZLE-BROWSER-MODULES-PER-DIMENSION`).
8. **5D `OriginalWorkScope` Drop panic** on child emits (`🔌️plugin/📜️declaration/📨️emission/🦀️.rs` `Emit::prepare_child_original`; `stall-5d-v1.md`).
9. **Pretty-JSON per-field child frames:** implemented but not verified (`pretty-scalar-batching-2026-12-01.md`).
10. **5D fill turn-count variance and `ClockStride` calibration** (`5d-fill-clock-replay-2026-12-01.md`).

## Fixed (reported)

- **Close stall:** 18 → 1 `step:no-items` turns.
- **Guest parser item charge:** 613k → 1.3k items for a 207 KB import.
- **Partial-lend ingress stall.**
- **UI replay poll:** a full history sort on every poll was removed.
- **5D settle-loop spin and grant stalls.**
- **3D retained clone binding:** 976 → 144 B.
