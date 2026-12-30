# Editable Layout source in PDF import

`importDocument` publishes through Layout interchange's PDF importer. The importer decodes the PDF, looks for the exact `layout.layout.json` attachment, parses it with Layout's strict schema parser, validates the graph, and refuses Drawing child references whose content is not present. It restores the whole attached Layout rather than projecting the PDF pages and emits `layout.pdf.editable-source`, with English and German notice text. Unrelated or absent attachments continue through the existing editable page projection.

The PDF decoder lifts attachments from the name tree, but skips malformed FileSpecs and can coalesce a repeated object reference. The importer also checks the retained PDF name tree to detect duplicate exact source keys and a named source that the decoder could not lift. Attachment JSON errors and malformed or missing source data fail rather than falling back to projection. Neutral test cases cover native snapshot equality, publication notice, unrelated attachments, duplicate, malformed JSON, and missing Drawing members. The PDF attachment test helper writes the file structure through the third-party `lopdf` library.

No focused Rust build or native-host test was run in this worker, to avoid duplicating the parent's ongoing build. Full validation remains pending.

## Verification attempt

`decode_pdf_with_password` assigns the complete resolved graph to `snapshot.objects` and retains the trailer with `/Root`; the catalog and name-tree objects are therefore available to the importer on that decoder path. The current exact `named_source_count` function compiled in an isolated Rust harness with stand-in PDF types and passed four graph cases: direct named entry, duplicate entry, unrelated entry, and UTF-16BE name. The harness is `check-pdf-name-tree.py`; this is not an end-to-end parser test.

`repo test-rust semio_s_artifact_layout_layout_io::interchange::pdf_attached_layout_restores_the_original_and_refuses_ambiguous_sources` reached repository Cargo preflight but did not run a test binary. The host volume had 4.7 GiB free after automatic reclamation, below the 8.0 GiB lane gate; Cargo exited 75. Shared build caches were not manually cleared while other builds were active. The actual importer and PDF test remain unverified by compilation and execution.

## Retained editor download regression

Added a registered Layout command test that drains the real segmented PDF download with `includeSource` enabled. It verifies PDF xref and stream lengths, reads the attachment through lopdf and compares the embedded JSON with the editor's separate native JSON export. The fleet test request is queued. This test has not executed locally. An isolated compilation of the exact source-writing branches passed independent PDF.js attachment extraction and recovered the original bytes of a Rust-generated Tender Layout, reopened the Tender, confirmed the default PDF did not carry the source and confirmed the 2 MiB source bound.

The localized PDF attachment control now discloses that it includes the complete editable Layout even when the visible PDF is restricted to selected pages. The generated JSON and Pack descriptors were updated and their exact round-trip agreement passed.

The real browser segmented-download consumer preserved the generated test PDF byte for byte with and without the Layout source, using raw identity chunks and an operation ID beyond JavaScript's safe integer range. PDF.js then recovered the attachment and Tender reopened it. This verifies the actual host's chunk consumption with the isolated encoder, not the full guest publication test.
