# Find and Go To within authored merges

Go To queries the captured worksheet's authored ranges before publishing its interaction selection. It resolves a covered coordinate to the range anchor and preserves coordinates outside merges. The lookup advances in the same paid original-source phases as worksheet discovery and confirms the worksheet identity and originating window before publishing.

Find normalizes its starting selection to the merge anchor and omits covered values from its candidate results, even if source XML retains hidden text. It checks authored merge coverage only for a match that could improve the next result, and skips further coverage work once an empty merge list is established. Its fixed-state cursor shares the existing grant-driven parser. Row-major order, wraparound, and the original source receipt are retained.

The portable probe compiled the actual Find state, literal matcher and merge cursor against worksheet-cell and worksheet-text adapters. Five Find and four Go To vectors passed in both namespaces. Openpyxl independently confirmed the bounds, results and hidden-value behavior on reopening. See `merged-navigation-probe.md` for the precise probe limits. Syntax checks and targeted whitespace checks passed. Added a mounted Go To law that invokes the registered action and checks that Copy returns the anchor text with the workbook unchanged. Full native and mounted verification remain pending.

The release remains alive in the host capacity queue. The dry-run collector was issued as request `29f74d93a7d2`; its client timed out while the worker still reported it requested. The follow-up status reader has not yet been admitted. No reclaimable processes or verified release artifacts were established.
