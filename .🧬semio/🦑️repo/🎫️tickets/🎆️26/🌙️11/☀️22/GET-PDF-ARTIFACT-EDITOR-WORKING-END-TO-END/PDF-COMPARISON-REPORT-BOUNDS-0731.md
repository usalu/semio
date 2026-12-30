# PDF comparison report bounds

The comparison result is published by `show_comparison_effect`, read by the view reducer, and decoded again by the Compare panel. Previously its decoder narrowed arbitrary JSON unsigned integers with `as usize`. A number above the Wasm32 range could become a different page, and the maximum representable page index could overflow when the panel added one for its visible page number. It also accepted a selected row outside the report and silently discarded malformed object identifiers.

The report schema and mounted decoder use portable page and count ranges. A page index leaves room for its one-based number on both word sizes. The decoder also checks that the active row exists and enforces the producer’s existing limits of 100 displayed changes, 16 related object IDs per change, and 121 Unicode characters per excerpt including the optional ellipsis. Numeric limits and malformed rows are rejected rather than being turned into a partial report. Valid ordinary reports use the same encoding and navigation.

The extracted Rust decoder, using a local JSON value stand-in, reproduced 11 admission mismatches at `20261228T073101434Z-1631-h03q8x`. Its current source agreed with all 18 language-neutral cases and Ajv at `20261228T073132786Z-4726-xayxw3`. The real serde_json round-trip regression is mounted in the PDF unit test. The pending repository compilation and exact browser acceptance must still exercise it. No Wasm build, browser run, or Pages change is implied by these checks.

The original fleet environment’s fresh g1-server readiness probe still reported an incomplete worker checkout observation at 07:26 UTC, run `20261228T072634053Z-73764-eh0is4`. The exact local Rel44 release and native check remained queued at 07:31 UTC.

## Per-page comparison tokenizer

The mounted comparison word collector now extends a single result vector, preserving whitespace splitting, word order, text-only filtering and the original object ID per word. It avoids building and discarding a temporary vector per text object while harvesting the same page. With identical output and 128 four-word runs, the extracted source allocator witness dropped from 1160 to 1032 requests for 512 words. Independently, the JavaScript Unicode property oracle agreed with all three neutral token fixtures, including nonbreaking spaces, em spaces, NEXT LINE, punctuation and duplicates. The before and after runs were `20261228T073447668Z-27738-flha2h` and `20261228T073458229Z-28204-t0ovya`. This measures that local collector with constructed page objects, outside PDF rendering and live browser timing.

## Wasm-width witness at 07:44 UTC

The exact extracted decoder and the same JSON value stand-in were compiled for `wasm32-unknown-unknown` and invoked by Node's WebAssembly engine. The export independently reported a four-byte `usize`, and all 18 cases matched, including both values above the portable one-based page limit. Run `20261228T074434498Z-74434-3b5d05` passed. This checks the actual word width and decoder logic with the stand-in. The real serde_json and editor browser integration still wait for the full build.
