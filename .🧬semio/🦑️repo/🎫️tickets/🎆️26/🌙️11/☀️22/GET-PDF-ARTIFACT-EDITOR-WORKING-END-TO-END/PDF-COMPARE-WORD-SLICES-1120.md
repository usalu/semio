# Compare word alignment yields within a page pair

The mounted comparison now retains its rolling scores, direction trace and input indices between scheduler steps. A word-comparison slice processes at most 65,536 score cells. The outer comparison advances the aligned pair only when its trace is complete. Cancellation remains checked by CompareWork before each step. Word keys are computed once when allocation succeeds, and string equality remains the fallback if the row or column key workspace is refused.

- The original whole-trace control failed the new budget test in `111729646Z-62200-9ekkrc`. The prototype produced 595 exact direction tapes against the previous algorithm in `111734657Z-62716-ev5ri6`.
- The mounted version passed the continuation control, including 63 slices for four million cells, in `111951156Z-89122-d94mcl`. The independent full report matrix and jsdiff reference matched 3,984 cases, including scratch and key admission controls, in `111951147Z-89123-df5skg`. The large report advanced 64 times including final handoff.
- Seven standalone Rust module tests passed in `112003833Z-92193-h7kzvt`, including no partial report during a large pair and exact retention/omissions. The local synthetic benchmark compared with the historical full matrix in `112009071Z-93007-bcqegf`: medians were 7.13 versus 14.71 ms for two 2,000-word pages, 7.21 versus 15.05 ms for 1,000 by 4,000, and 7.18 versus 14.26 ms for 4,000 by 1,000.

The slice covers the word score loop. Page extraction, page alignment, trace allocation and final report traversal still use their current separate boundaries. Original-owner grants and full browser timing remain pending.
