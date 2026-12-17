# 6181 Wand Paired Timing

The public 6181 run `20261213T115415213Z-90085-u7ypb7` recorded an exact 136/104 Wand outline, 21,497.5 ms from the capture start to visible, 293 actor records and 2,496 worker poll records with no dropped records. The instrumented asset hashes and archival compiler limitation are recorded in `🗑️generated/wand-6181-paired.json`: the retained unstripped lane has since changed and is not an independent byte witness for this package.

Restricting to complete spans before visible, 292 actor guest intervals total 20,920.2 ms and 2,495 worker polls total 20,663.3 ms, with poll median 9.1 ms and p95 9.6 ms. Guest intervals do not overlap one another in this sample. Of the 292 turns, 158 carried/more-work intervals total 19,843.8 ms, 114 idle/idle total 616.5 ms and 20 batched/more-work total 459.9 ms. Adjacent fully contained actor calls have 113.7 ms aggregate positive post-answer gaps, largest 21.8 ms. These are elapsed intervals, not CPU profiles; they indicate that most observed time resides inside the guest poll/turn boundary rather than between calls. They do not identify which native stage or algorithm dominates, nor establish CPU utilization.

Polls in the capture made 3,388,580 monotonic and 3,463,840 operation clock imports. All 2,495 pre-visible polls report stage null. One start-boundary actor record is partial and excluded. The initial strict summary discarded 184 otherwise plausible turns because separately collected worker and main timestamps were inverted by approximately 0.1 ms; the corrected summary accepts up to 0.2 ms apparent inversion and clamps negative reply estimates to zero. This is a measurement tolerance, not proof of synchronized clocks or a request identity. Temporal matching remains descriptive and overlap is reported.

## Optional phase witness

`wand-stage-overlay.ts` validates the witnessed 6181 selection source hash and produces only a generated overlay. The helper `wand-stage-probe.rs` is included only by that overlay through `SEMIO_WAND_PROBE_RS`. It wraps each retained selection step and close turn with a monotonic elapsed timer and emits one `WAND_STAGE_V1` aggregate when the selected owner reaches terminal close; no WIT or public export is changed. The single-thread witness detects another Wand owner and marks conflict; discard a conflict sample. Crashes or unfinished closes produce no terminal record. Values cover wrapper time for the numbered turn, not isolated pure algorithm time.

- 0: initialize; 1: parse path.
- 11: source geometry; 2: resolve and copy source.
- 10: initialize selection; 9: construct retained flood source; 3: flood/shape advance.
- 4 and 5: restore/merge, when used; 12: direct result count.
- 6: reserve spans; 7: produce spans; 8: publication.
- 13: close turns, including retirement; it may extend past visible selection.

The overlay generation passed `20261213T115857957Z-22568-74xns2`; helper aggregation passed a native smoke test `20261213T115829099Z-17660-k4vt93`. The overlay has not yet been compiled in the real component or run. To integrate later, set `SEMIO_WAND_PROBE_RS` to the absolute helper path and wire the generated overlay as the selection module in an isolated candidate build; preserve an untouched equal-input baseline and separately verify each candidate receipt. Capture the terminal line and exact output pixels for both variants. Alternate their order and repeat; compare guest elapsed, poll count and wall time, and reject samples with conflict, missing close, unrelated work, or changed input. Added clock reads and terminal logging change execution cost and can consume deadline time; do not treat instrumented timings as an unperturbed baseline or change existing deadline checks.
