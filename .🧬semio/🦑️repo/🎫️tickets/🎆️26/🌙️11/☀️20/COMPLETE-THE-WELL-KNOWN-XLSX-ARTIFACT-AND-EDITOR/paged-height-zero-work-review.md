# Height-zero selected page review

Real `PagedList` source: `🎟️reservation/🪪️header/🦀️.rs:12–22`, `🎟️reservation/🔎️selection/🦀️.rs:49–55,67–77,93–119`, `🎟️reservation/♻️release/🦀️.rs:17,25–28,35–51,54–80`.

For an inline list whose entire logical capacity fits one 4 KiB physical page, root height and selected path length remain zero:

| Phase | Selected Work |
| --- | ---: |
| Inspect header | 1 |
| Select reservation from paid header | 3 |
| Reserve absent root leaf metadata | 5 |
| Reserve root leaf payload | 7 |
| Select release from paid header | 3 |
| Release empty leaf payload | 7 |
| Release empty root leaf metadata | 5 |

No height-zero selected phase alone exceeds 8. The 7-Work phases leave at most one Work for all enclosing callers. In particular `clipboard-scoped-presence/worksheet-presence.rs:192–201` retains one Work for its parent, leaving exactly 7 before any other packet/snapshot/work-return wrapper; do not assume further wrappers are free. The old direct `reserve_one_funded` has the broad, source-independent selection bound, so the separately stored paid header and selection are required. The selected owner must use its actual grant, result and allocation marker as in `stack-selected-release/bitmap.rs:23–30,35–46`; never recompute a selection after source mutation.

A shallow partition can avoid the height-one inner-list path only if every inner list is limited to at most `4096 / size_of::<T>()` elements and never extends past that page, including a partial final page. The 16,384 ordinal slots need at least 16 full u32 page owners; Hit page count depends on actual Hit layout. These owners themselves need authenticated stable placement, bounded indexing, paid construction and cancellation-safe retirement. `reservation_binding` includes the list address and backing pointer/epoch (`🔎️selection/🦀️.rs:28`): do not move an inner owner while its header or selection is pending, and do not mutate it between selection and execution. Allocating or scanning an outer Vec synchronously would recreate the unbounded problem; its own page selection and cleanup cannot silently require a height-one radix path.

Pop and append are separate transitions with their own real Work, as are 1-Work receipt/phase handoffs, source/route checks and packet closure. The selected helper is a credible ingredient, not proof the composed mounted job fits 8 or that all owners remain closable after cancellation. No builds were run.
