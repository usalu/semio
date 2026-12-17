# Original Worksheet Rich Text and Xstring Comparison

The staged SpreadsheetML decoder holds only enough lookahead for one escaped surrogate pair. It preserves malformed spelling, decodes a legitimate escape once, and accepts an escape split between direct Text and CDATA fragments of one `<t>` element. It resets at the next `<t>`, so two neighboring rich-text runs cannot accidentally form an escape. The synchronous decoder keeps its existing traversal and shares the surrogate conversion with the incremental decoder.

Run `20261213T001202820Z-90420-dfet75` passed four Rust fixture tests. It compared all 65,536 possible single UTF-16 escape values with the existing decoder and checked 6,020 mixed inputs against Python's UTF-16 implementation and the existing codec. It also checked surrogate pairs, malformed tokens, literal escape spelling, queue bounds and resets between text elements.

Run `20261213T001429724Z-93563-sx3ziu` passed nine focused tests, including inline and shared-string rich entries. Those cases composed the staged namespace-aware traversal, Xstring decoding and bounded comparator. ElementTree independently selected the visible text and SQLite checked byte equality. The comparison accepted a repeated, value-identified Unicode scalar under a short grant and rejected a different scalar in its place. The fixture models the retained effects and starts with an already selected rich-text XML entry.

Run `20261213T001619112Z-96008-5cbi1f` passed ten focused tests. It added twelve selector cases for inline rich strings, escaped and plain scalar text, formula precedence, array formulas, shared-formula masters, unresolved followers and empty values. The vocabulary exports passed syntax validation in run `20261213T001706586Z-97002-at4hzb`.

Full retained ancestry admission and its Work accounting, actual SST entry issuance, shared-formula follower resolution, native Store publication and mounted registration remain open. No live product path was edited.
