# Empty block hint in the proof host

The BlockList host shows its localized empty-step hint only when the step has no blocks and the scene has a nonempty palette. The same predicate controls the estimated empty-step height. Existing localized strings are unchanged.

The live host and the proof clone at `/private/tmp/claude-501/s/302096737851/scratchpad/w` have the same change in `🧩️BlockListHost/🟦️.tsx` and `🧩️BlockListHost/🧭️model/🟦️.ts`. The clone also contains earlier, separate host patches; it is not interchangeable with the live host. Credit this palette-hint change in the generated proof when using that clone.

The language-neutral `block-list-empty-hint-cases.json` covers empty and populated palettes and empty and populated steps; `block-list-empty-hint-check.test.ts` checks the model against SQLite. Integrated browser verification remains necessary.

## Presentation fixture alignment

The renderer presentation test used an empty palette while requiring the localized instruction to add a block from that palette, which conflicts with the authored empty-step predicate and the neutral SQLite cases above. The positive test now uses the existing nonempty palette; a separate localized assertion requires the hint to be absent with an empty palette. Existing text and assertions remain. The focused real React/jsdom suite passed all 14 tests in receipt 20261228T091234029Z-74008-hrkm2r.
