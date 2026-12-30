# Layout story typography preflight

The report previously resolved every authored style run for each placement of a threaded story. It reconciled duplicate warnings only after formatting them. The report now computes the unique type-size and unavailable-family findings once per story and reuses their original order at each placement.

The language-neutral fixture `story-typography.json` includes repeated unavailable families, fonts in the bundled catalog, and the 8 point threshold. The Rust panel test uses the real document model and font catalog. The `layout-story-typography.mjs` witness compiles the authored detector and call site with an instrumented style index, then compares the notice sequence with SQLite. With 768 style runs in 320 placements, the old call site resolved styles 245,760 times in run `20261228T084150664Z-79979-px42qg`. The updated call site resolved them 768 times in run `20261228T084215961Z-80724-r15n7i`. The mounted panel tests remain pending.
