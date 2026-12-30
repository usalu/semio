# Original-first exports for placed images

PDF, SVG, and PNG now ask for the qualified Original of an ordinary placed image before reading its prefetched preview. Linked content without a committed Original address keeps its existing preview route. The source admission binds the current Store snapshot and operation to the exact link and canonical BLAKE3 address. Existing paged digest verification, format decoders, trim, transforms, and pixel reduction remain in the render path.

A typed Missing or Unavailable result changes only the active placement. The retained reader and any collected pages return custody first. One funded transition then admits the existing preview, and a second funds retiring the local image cursor. The image draws through the ordinary preview codec and the export report records the localized Original-unavailable loss. Another placement of the same link remains independently eligible. A wrong body, malformed receipt, mismatched authority, or unreadable fallback preview refuses the output. The code creates no new permissions or prompts.

The signed browser Store now keeps a terminal read’s exact open identity until its guest reconciles it. A failure from an in-flight source retains the source identity until an exact Hub terminal frame or socket settlement. The former route discarded the open identity as soon as it delivered the failure. Four focused cases reproduced the former failures in `20261227T114734167Z-90161-x7trv6`. The two actual Store suites passed 33 tests in `20261227T120131106Z-48207-llxbmb`. An independent Python binary witness reproduced all four terminal receipt frames and the little-endian open reconciliation. That run also parsed 13 changed Rust files with the pinned compiler (`20261227T120218970Z-51528-wgazxu`).

The lightweight Rust witness recompiles the actual placement eligibility, reader and page retirement guards, work quote, and placement transition. It checked split ownership, authority mismatch, cancellation, copy/depth grants, one-fuel underfunding, valid preview fallback, missing preview refusal, corruption refusal, and independent decisions for two placements of the same link. The one-fuel test reproduced an insufficient transition budget before the guard (`20261227T120052107Z-45739-abpv7n`). It passes after the fix (`20261227T120131079Z-48206-us5ph2`).

The neutral fixture includes distinct red Original and blue preview sources, fixed placement and paper samples, and six mounted success or refusal cases. Noble verifies the authenticated source and different preview digest. Skia, Sharp, and Poppler independently rendered page, placement, and paper samples across PDF, SVG, and PNG. The reference oracle passed in `20261227T120256781Z-54237-sal4q0`. Set `SEMIO_ORDINARY_ORIGINAL_OUTPUT` to an existing ticket output directory for the mounted test; the same oracle accepts that directory to compare the exported files.

```sh
repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-layout-layout-editor --features testkit placed_images_export_verified_original_or_preview_after_retirement
repo tools exec --light --language=en node -- "$TICKET/ordinary-original-image-oracle.mjs" "$LAYOUT_EDITOR" "$SEMIO_ORDINARY_ORIGINAL_OUTPUT"
```

The mounted test is authored and its source passed syntax checks. The full native build and mounted file comparison await the next live integration cycle. No frozen POC source changed.
