# PDF print bleed

The PDF export palette accepts optional uniform bleed in points under **Bleed (pt)** in English or **Anschnitt (pt)** in German. Empty or zero keeps the PDF trim-sized. For a requested bleed of `b`, a page of width `w` and height `h` has MediaBox and BleedBox `[0 0 w+2b h+2b]` and TrimBox `[b b w+b h+b]`. Each page is measured separately. Layout saves the original page dimensions.

The writer translates trim-local artwork by `(b, b)` inside an explicit media clip. Its transparency Forms use the same extent in trim-local coordinates, so the Forms preserve existing artwork outside trim. The art, page background, and intrinsic frame clips use their original trim-local geometry. Artwork that ends at trim produces a white margin beyond that edge. Use artwork extending past trim to fill the bleed.

The neutral fixture `bleed.json` includes the command inputs, all three boxes on two different fractional page sizes, and 20 colored and unpainted sample positions. The native tests consume it for command decoding, typed request refusal, multipage writer geometry and stream structure. The independent oracle validates the JSON Schema via Ajv and compares PDF.js results with a PDF authored by Skia. The warning-free source-fragment mode uses the actual page, stream and Form templates from the Rust writer.

- Tree-sitter parsed all 17 Rust files. Invocation `20261227T115620265Z-26446-wxx7fj`.
- PDF.js matched all three boxes and 20 paint samples with the live writer fragments. Invocation `20261227T115640044Z-28265-3pw4bs`.
- The old trim-sized Form BBox test rejected a false bleed at page 1, position `(2.5, 6)`. PDF.js painted white where the independent output painted red. Invocation `20261227T115639945Z-28266-s0ufyr`.

Run the lightweight source-fragment check from the repository root.

```sh
repo tools exec --light --language=en node -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/layout-pdf-bleed-oracle.mjs' --writer .
```

Actual native PDF output and the browser palette remain to be verified on a build that includes the live sources. Once the scheduled proof build is clear, run the focused integration fixture with an existing ticket output directory as `SEMIO_EXPORT_PAGES`, then run PDF.js against the resulting PDFs. The negative control can also be repeated with `--writer . --trimmed-forms`.

```sh
repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-layout-layout-engine-export --features testkit --test pages bleed::
repo tools exec --light --language=en node -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/layout-pdf-bleed-oracle.mjs' --exported '<SEMIO_EXPORT_PAGES directory>'
```

For browser acceptance, open **Export PDF**, choose all pages in a document with two different page sizes, and enter **4.5** into **Bleed (pt)**. Wait for the downloaded PDF and verify all three boxes and the paint outside trim against the fixture. Export the same document again with the field empty to verify the trim-sized default. Use text and a drawing or image crossing each trim edge to exercise both direct paint and transparency Form paint.
