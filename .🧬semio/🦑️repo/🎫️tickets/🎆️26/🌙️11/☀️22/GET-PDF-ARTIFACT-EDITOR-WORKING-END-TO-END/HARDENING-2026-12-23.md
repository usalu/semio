# PDF robustness hardening (2026-12-23)

State: **patch only, nothing compiled, no Rust test has run.** `🗑️generated/BUILD-HOLD` existed from 21:14 to the end of this work (checked 21:36), so the tree is untouched. `patch -p1 --dry-run < "$T/hardening.patch"` from the repository root applies cleanly (checked 21:36). It now includes the four follow-ups below. `rustfmt` is not installed for either toolchain, so the patch is not even syntax-checked.

`B/` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/`. Finding numbers are those of `AUDIT-ROBUSTNESS-2026-12-23.md`. Finding 8 is out of scope.

## Limits

| Limit | Value | Applies to | Why this value |
| --- | --- | --- | --- |
| `DECODED_STREAM_MAXIMUM_BYTES` | 256 MiB | each filter stage of each stream on the unbudgeted paths | A4 at 600 dpi CMYK is 139 MB; the guest refuses unbounded work at 435 MB of 512 MB |
| `DECODED_DOCUMENT_MAXIMUM_BYTES` | 384 MiB (32 bit), 4 GiB (else) | `Resolver::resolve_all` (the reference read) | below the guest ceiling; native multi-page scans stay open |
| `MAX_PIXELS` | 2^28 | one JBIG2 bitmap; any expansion of a CCITT image to one byte per sample | existing JBIG2/JPX limit; one byte per pixel is 256 MiB |
| `MAX_PACKED_BYTES` | 128 MiB, at most 2^20 rows | the packed output of one CCITT decode | A0 at 600 dpi is 70 MB |
| `MAX_DECODE_PIXELS` | 3 * 2^27 | all bitmaps and grids of one JBIG2 stream, cumulative | a page at the pixel limit plus half again |
| `MAX_DECODE_WORK` | 2^31 | pixels composed by one JBIG2 stream | bounds text and halftone placement counts |
| `CID_METRICS_MAXIMUM_ENTRIES` | 2^17 | one `/W` or `/W2` array | every CID twice |

Legitimate files these still refuse:
- **Download as PNG and redaction** of a CCITT image above 2^28 pixels (A0 at 600 dpi): both expand to one byte per pixel. How redaction reports it was not traced. Open, save and the page preview have no such expansion (not run).
- A JBIG2 page above 2^28 pixels, and one above about 201 million pixels coded as a single full-page region. JBIG2 has no row-by-row decode: regions compose onto a whole page, so this is not a simple change and was left.

The mounted natural-file import already had a per-document ceiling (`typed_output_ceiling`); it is unchanged.

## Findings

| # | Verdict | Change | Test (not run) |
| --- | --- | --- | --- |
| 1 | Confirmed by following the code, and wider: `decode_stream` used `usize::MAX`, and so did `decode_stream_admitted`, the controlled xref cursors in `🔗️xref`, `PdfByteGraphCursor` on the reference import and `admit_interpreted_streams` | `decode_stream_within`; ceilings passed to Flate, LZW, ASCII85, RunLength; xref recovery keeps the cursor's ceiling; all listed callers bounded; document budget in `resolve_all` | `every_filter_stage_stops_at_the_admitted_size` (6 streams, exact size admitted, one byte less refused), `xref_compatibility_recovery_keeps_the_admitted_output_ceiling` |
| 2 | Confirmed | packed size checked before any allocation; without `/Rows` the next row past the limit is `TooLarge`; run arithmetic saturates (a `u32` overflow was also possible) | `ccitt_admits_large_scans_and_refuses_oversized_headers` |
| 3 | Confirmed | page growth goes through `Bitmap::extend`; first-region page through `Bitmap::new`; `region.y + height` in `u64` | `jbig2_admits_large_pages_and_refuses_oversized_segments` |
| 4 | Confirmed | one `Budget` per stream decode covers every bitmap, symbol copy, grid and composed pixel; referred segment count checked against the stream length (it pre-sized a vector from a 29-bit value) | same test |
| 5 | Confirmed | new `⬇️lift/📏️cid-metrics`, shared by the lift and the graph projection. The schema has no compact form (`widths: Vec<f64>`), so past the budget the array is not typed and `/W` or `/W2` stays verbatim in `extra`, which is written back | `cid_width_arrays_expand_within_one_budget_and_are_otherwise_kept_as_written` |
| 6 | Confirmed; the save effect too: a changed `Annots` list is re-lowered from the typed page | an unresolved `GoTo`, `GoToR` or `GoToE` becomes `Unknown` with its entries as written; an unliftable `/A` or `/Dest` of a link, widget, screen or outline item stays in `extra`; lowering never writes a kept key a typed field already wrote | `a_target_outside_the_page_list_survives_every_kind_of_rewrite_without_an_object_number` |
| 7 | Confirmed, narrower: the original entry is lost only when the graft rewrites the page's `/Resources`; otherwise it stays | such a rewrite over an unreadable `/Resources` or section is now an export error naming the entry, instead of a silent replacement | `a_write_that_would_replace_an_unreadable_resource_entry_is_refused` |
| 8 | Out of scope | | |
| 9 | Confirmed (the same in `predictor_of` and the controlled decoder's parameters) | CCITT and predictor integers outside their type are refused; the stream then stays as authored with its original `/DecodeParms` | `ccitt_parameters_outside_their_range_are_refused_instead_of_wrapped`, `predictor_parameters_outside_their_range_are_refused_instead_of_wrapped` |
| 10 | **Rejected**: `Table::decode` returns once `length > 32`, so the `u8` never exceeds 33 | none for the finding. A real neighbour is fixed: a custom table range of 64 bits or more overflowed `1i64 << range`; ranges above 32 are now malformed | JBIG2 case "Huffman table range of 64 bits" |

How a refusal shows: an image that a codec refuses returns `None` to the preview, which by the scene's existing contract paints a placeholder and the localized page notice (read, not run). Stream and export refusals are `PdfEngineError::Malformed`; its text is English only, as for every engine error today.

## Follow-up 1: a kept value must not hold an object number

**Yes, it could name a different object.** Read in the current tree (`B/🚪️io/📤️export/`):
- `🧬️encode-and-reconcile/🦀️.rs:56` (condition at line 52): the export profile, or a snapshot without a retained graph, lowers everything from object 1 and carries no graph object. A kept `7 0 R` names whatever got number 7.
- `🧬️encode-and-reconcile/🦀️.rs:302-330` (`regenerate`): typed objects are lowered from `max + 1`; `rewrite_refs` runs only over carried retained objects (line 327) and the trailer, never over typed `extra`; objects the lift read are dropped (line 304). A kept number dangles, and one above `max` collides with a new object.
- `🪡️graft/🦀️.rs:99` (`adopt`): every number found among the freshly lowered objects is remapped, so a dangling number in that range is silently retargeted.

Change: new `⬇️lift/🧷️detached`. Every value this work keeps (unresolved go-to entries, `/A` and `/Dest` in `extra`, `/OpenAction`, named destinations, `/W`, `/W2`) is lifted without references: a referenced dictionary value is inlined, a reference inside an array (the page of a destination, a shared width array) is `null`. A graft that leaves the object untouched still writes the original bytes; a re-lowered copy says `[null /Fit]`. The exact old target is therefore not preserved. Inlining is bounded (depth 6, 2^20 items). The test rewrites by graft, by regeneration and by full export lowering.

**Not fixed, same hazard, older than this work:** the other verbatim lanes (`page.extra`, `info.extra`, font, form and annotation `extra`, the entries of `Unknown`, `Rendition`, `Transition` and `SetOCGState` actions, `catalog_extra`) still write references unchanged through all three paths. The write side is the one place that could fix them all; it needs its own decision.

## Follow-up 2: A0 fax scans, reduced by area

`decode_reduced` walks the runs of each row into one accumulator row and emits one 8-bit sample per `step` by `step` block; rows missing from the data count as white. `decode_rows` still paints packed rows for every other caller.

- **Boost** (`visible_coverage`): the darkness of a block with ink is `255 * (0.25 + 0.75 * sqrt(ink / area))`, and 0 without ink. It is monotonic, a full block stays 255, and a one-pixel line stays at least a quarter dark at any step. It also darkens dithered or halftone scans.
- **Which value is ink:** the one `/Decode` shows darker (or paints, for a stencil): bit 0 by default, bit 1 with `[1 0]`. `/BlackIs1` is already in the bits, so it needs no case of its own.
- **Sample format:** 8 bits; a sample is the share of set bits, so the original `/Decode` still applies linearly and `/ImageMask` gives coverage as alpha. For that, `🎭️sampled-alpha` now accepts an 8-bit stencil (the lift forces 1 bit for masks read from a file).
- **Preview** (`reduced_fax`): 1-bit CCITT images that are DeviceGray, CalGray, one-component ICC or a stencil, without matte or colour key, with an edge above 256 pixels. 256 is the preview raster's own edge, so an upright image is sampled once; a rotated or skewed placement still point-samples the reduced samples and can thin lines. Other spaces (Indexed, Separation, DeviceN) keep the full expansion, refused above 2^28. A large CCITT image used as a soft mask or stencil mask of another image is still refused above 2^28.
- The preview path has no cancel or progress (`&mut |_| true`); the time bound is the packed limit (at most 2^30 pixels). A0 repaint time is not measured. Images between 257 pixels and the old point-sampling range now look grey-smoothed; existing preview comparisons against MuPDF, if any cover such a fax image, may change.

Tests: `ccitt_area_reduction_during_the_decode_matches_pillow_and_keeps_thin_lines` (horizontal, vertical, diagonal one-pixel lines and solid blocks at steps 2, 5, 14; block counts before the boost) and `reduced_coverage_is_monotonic_from_nothing_to_solid`. The expected counts come from Pillow `reduce` and were checked against a pixel count of the libtiff-decoded payload (12 of 12 equal); the Rust itself has not run.

## Follow-up 3: named destinations and array `/OpenAction`

An array `/OpenAction` outside the page list becomes an `Unknown GoTo` action. The typed named destination has no raw form, so an unresolved one (from the name tree or `/Dests`) is kept under `/Dests` in `catalog_extra`, in both the reference lift and the mounted controlled lift. A name-tree string key is therefore written back as a `/Dests` name key, which a viewer does not find by string lookup; its target was already not a page.

## Third-party checks done
- `hardening-fixtures.py` (run with `.venv/bin/python -I hardening-fixtures.py <B>`, already applied to the patch): CCITT and JBIG2 MMR payloads decode back to the expected image in libtiff (including the blank A0 page); Flate from zlib, LZW from libtiff, ASCII85 from Python `base64`. RunLength, the JBIG2 segment headers and the PDF documents are handwritten.
- `hardening-quartz-check.py` (Apple Quartz via `sips`): the 64 by 32 JBIG2 page matches exactly. It does **not** confirm the other two legitimate JBIG2 cases: the unknown-height page renders blank (the fixture has no end-of-stripe segment), and above about 4960 pixels width Quartz draws an extra black band over the rows above the rectangle. libtiff reproduces the same payload without the band; the cause was not investigated.

## Stacking

`stack-patches.py` with `hardening.patch` and `FEATURE-PATCHES/1` to `6`, in that order (21:36): all seven apply, no fuzz; only `🖱️object-edits` is touched twice (patches 2 and 5). `reference-translation.patch` did not exist yet, so it is not in the stack.

## To run (after the hold), one at a time
```
patch -p1 < "$T/hardening.patch"
M='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.toml'
CARGO_GATE_PRIORITY=6 sh "$T/cargo-gate.sh" harden-codecs test --lib --manifest-path "$M" -p semio-s-artifact-stdio-pdf-paint-codecs
CARGO_GATE_PRIORITY=6 sh "$T/cargo-gate.sh" harden-filters test --lib --manifest-path "$M" -p semio-s-artifact-stdio-pdf-filters
CARGO_GATE_PRIORITY=6 sh "$T/cargo-gate.sh" harden-streams test --lib --manifest-path "$M" -p semio-s-artifact-stdio-pdf-graph-projection -- filters::tests
CARGO_GATE_PRIORITY=6 sh "$T/cargo-gate.sh" harden-xref test --lib --manifest-path "$M" -p semio-s-artifact-stdio-pdf-xref-stream-tests
CARGO_GATE_PRIORITY=6 sh "$T/cargo-gate.sh" harden-export test --lib --manifest-path "$M" -p semio-s-artifact-stdio-pdf-io-export
```
Package names are confirmed against the manifests, the members of `📖️pdf/Cargo.toml` and the test mounts (`filters::tests` in the graph-projection mirror, the section tests in the xref-stream-tests companion). No run has confirmed them.

## Unproven and open
- Compilation, every test above, and the wasm target.
- The CID, GoTo and resource cases have no third-party comparison.
- The controlled lift's new branches and their retained-byte accounting; agreement of the reference and controlled lifts on `catalog_extra`.
- The preview change and the 8-bit stencil have no test of their own (only `decode_reduced` and the boost).
- `PdfByteGraphCursor` and the interpreted streams are bounded per stream, not per document.
- Memory of the preview and redaction after decode (RGBA of a 2^28 pixel image) is not bounded by this work.
- Files outside the assigned four folders are touched: `📥️import` (two ceilings), `⬆️lower` (kept keys), `🔎️graph-projection` (same lift fixes), `🎞️paint-codecs` (limit and test mount), `✏️editor/🖼️page/🔆️image-preview` (one new function and the sample resolver), `🔨️modules/🖼️images/🎭️sampled-alpha` (8-bit stencil).
