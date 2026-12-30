# Large marquee selection cost

The React canvas pointer-up handler (`🖋️InkCanvasHost/👆️ink-pointer/🟦️.ts:541–549`) computes rectangle hits through `inkItemsIntersectingRect`, resolves each hit, then runs `doc.blocks.some` for each resolved hit to keep top-level blocks. With N top-level blocks and H hits, that predicate performs up to N×H ID comparisons synchronously on the pointer-up path; a marquee covering most blocks gives a quadratic comparison bound. The hit helper (`📐️ink-geometry/🟦️.ts:210–219`) flattens nested groups, filters visible and unlocked nodes and applies containment or intersection.

An isolated TypeScript seam is to build a Set of top-level IDs once per selection and use membership for each resolved hit. Preserve hit order, nested-group exclusion, duplicate-ID behavior, visibility, lock state, contained versus intersecting geometry and additive selection. The existing mounted domain-interaction test includes a rectangle marquee (around line 178), but not a large-input cost or complete parity proof. A language-neutral fixture and independent existing-predicate oracle should cover those edge cases, followed by a benchmark of actual pointer-up with the current release candidate. This is a source-derived work bound, not a measured latency claim. No source, fixture or build changed.

## Implemented browser-only membership improvement

The pointer-up path now passes the already-resolved hits to `topLevelMarqueeHitsV1`, which constructs a Set from the current top-level block IDs once and filters hits in their original order. Geometry, group flattening, visibility, lock state, rectangle containment, selection merge and pointer handling are unchanged. Duplicate top-level IDs retain the original membership semantics. The React canvas pointer files were absent from both the captured native descriptor receipt and the prior WASI receipt inspected; neither capture nor release process was changed.

The language-neutral fixture `🧫️marquee-top-level.json` and schema `🧫️marquee-top-level.schema.json` are exercised by `🧪️marquee-top-level.test.ts`, with AJV schema validation and the former `some` predicate as an independent behavioral oracle. The cases cover hit ordering, nested group exclusion, null/missing hits, duplicate IDs, hidden/locked blocks, containment and intersection. A 5,000-block/5,000-hit instrumented work measurement produced 12,502,500 top-level ID reads for the original predicate and 5,000 for the Set implementation; this is a count of lookup work, not an end-to-end browser latency measurement. The test first failed on the old 12,502,500 reads (run 20261228T032537632Z-73937-drkmxo) and then passed both cases after the change (run 20261228T032551645Z-74858-0f2bv5). The existing mounted React pointer-up marquee test passed via focused Vitest (run 20261228T032551648Z-74859-8v309s; one test, 15 skipped). No full browser or release build was run.

## Indexed hover on large documents

The mounted neutral fixture in `✍️text-commit.json` places 5,000 distant widgets and a width-20 stroke in a canvas and moves the pointer through three known hits. The stroke sample is 12 world units away from the single-point path, outside its center-line extent and inside the hit margin. All three hit IDs were already correct, while the old path did three complete geometry scans in `20261228T053530345Z-3561-uhdgdy`. The current path used the spatial index and completed all three samples with zero complete scans. It verifies candidates against exact geometry in reverse paint order, preserving visible, locked, overlapping and rotated item behavior. Optimistic block projections still use their current geometry if they differ from the indexed published projection. All 152 mounted cases passed in `20261228T053818799Z-18417-dh5sq2`.

A seeded fast-check corpus of 300 generated scenes compared the indexed hit against Lodash `findLast` over the paint order and exact reference predicate. It passed 9,621 assertions in `20261228T053927461Z-25184-t977zk`, including negative coordinates, groups, invalid hit misses, exact stroke widths, rotations, visibility and locks. This verifies candidate correctness and the number of full scans. No end-to-end frame latency was measured.

## Localized marquee uses the spatial index

The mounted 5,000-block test selects one fully enclosed widget and ignores a nearby locked widget. The selected ID was already correct while the release path made one full search in `20261228T054742580Z-25419-h6gprd`. The current path reuses cached top-level IDs and the spatial grid and applies the same containment or strict intersection policy to candidates. It retained the same selected ID with zero full searches. Optimistic geometry still uses its authoritative current blocks if it differs from the index. The mounted suite passed 157 cases in `20261228T054845721Z-48223-mm87i6`. The four spatial and prior neutral marquee checks passed 9,933 assertions in `20261228T054845721Z-48221-kt3ja7`, including 300 randomized marquee scenes checked by a separate Lodash oracle. This verifies candidate parity and scan counts.

## Indexed press outside a block edge

At 50% zoom, an ordinary press eight world units outside a widget still selects that widget through the existing slop. The mounted fixture correctly selected the widget but made a full 5,000-item geometry scan in `20261228T055018225Z-67454-iqzsu3`. Pointer press and hover now share the indexed lookup when their block arrays match the mounted index. The geometry step still uses the original exact tolerance, including rotated edges. The 158-case mounted suite passed in `20261228T055128967Z-80028-mzrwft`, and the Lodash and fast-check comparative suite passed 19,554 assertions in `20261228T055129290Z-80027-i4juj5`.

## Local geometry benchmark

The repository-managed Bun probe `🧪️indexed-canvas-benchmark.ts` compares the old and current production geometry paths using the same read-only block data. It first verifies all 200 press hits and 200 localized marquee outputs for each canvas. Run `20261228T061148147Z-98459-luw2c7` reported the median of seven warmed executions for each 200-query batch.

| Blocks | Build index once | Scanned press | Indexed press | Scanned marquee | Indexed marquee |
|---:|---:|---:|---:|---:|---:|
| 5,000 | 0.785 ms | 20.710 ms | 0.169 ms | 33.779 ms | 0.169 ms |
| 20,000 | 3.002 ms | 82.780 ms | 0.086 ms | 157.178 ms | 0.175 ms |

These are local geometry timings for evenly distributed blocks and small queries. They do not measure browser frames, guest round trips, optimistic fallback scanning or extremely dense overlap.

## Connector targeting

Connector pointer hover, first press, and endpoint drag resolve candidate anchors through the same retained spatial index as other pointer selection. The index is used only when it represents the current block array, with an exact search retained for unrendered draft changes. Connector geometry and anchor hints use the indexed ID resolver. Rotated geometry, zoom-scaled snap tolerance, reverse paint order, visibility, connector/stroke/group exclusions, and optional explicit exclusion are preserved.

On the neutral 5,000-block fixture, four pointer moves previously flattened the entire canvas four times in 20261228T064203150Z-70580-okmbl1. The updated mounted suite passed 187 tests in 20261228T064353016Z-80187-o5txcx and the same check reported no full-array scans. A separate lodash and fast-check oracle independently inverse-rotated candidates, checked filtered paint order and compared exact outcomes with the unindexed fallback, alongside the neutral queries. All four Bun tests and 25,957 assertions passed in 20261228T064340049Z-79083-va8cfh. These are source tests. No browser frame-time or exact release performance claim is made.

## Context actions and empty-space editing

Context-menu hit collection now uses exact spatial candidates front to back and preserves the actor request's overlapping block order. Empty-space double-click uses the indexed top hit and direct mounted blocks use the current indexed ID lookup. If the event reaches a changed optimistic block array before the index is updated, the current block geometry is still read directly. On the neutral 5,000-block canvas, the two interactions previously performed two complete scans in 20261228T072336058Z-56073-bqwlmk. The 225-test mounted run 20261228T072422475Z-60722-9oizog preserved hit order and the inserted world coordinates with zero full scans. The four comparative fast-check/Lodash tests passed 45,199 assertions in 20261228T072439173Z-62579-1e1tjo.

In the synthetic Bun geometry benchmark 20261228T072533980Z-67715-zhn87p, 200 context stack queries returned exactly the same item IDs. Their median went from 21.409 ms to 0.126 ms on a distributed 5,000-block model and from 79.960 ms to 0.097 ms on the 20,000-block model. These sample local CPU geometry queries, excluding full UI actions, paint and optimized bundle execution.
