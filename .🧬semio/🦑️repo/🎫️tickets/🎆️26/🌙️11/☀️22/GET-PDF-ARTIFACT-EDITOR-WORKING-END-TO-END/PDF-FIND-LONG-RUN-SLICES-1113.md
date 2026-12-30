# Find continuations within a long text run

The interactive document scan now advances at most 32 pages and 16,384 text/object work units per host step. It keeps the exact current object, its original UTF-8 byte position, the folded offset, KMP prefix state and the hit address. Query and source ownership still use the existing continuation epoch and sequence. A resumed result keeps its original folded offset and the shared address of prior hits from its object.

- The language-neutral fixture failed on the old whole-run scanner in `111001684Z-28347-rvaa9b`: the first case took one turn instead of six. The mounted matcher passed nine independent JavaScript fixture cases in `111235047Z-82498-f5lm59`: overlapping hits, expansion boundaries, astral characters, a long late hit, dense results, exact budget completion, empty runs and isolation between runs. It also checked distinct cursors sharing a compiled query and byte-for-byte result parity with synchronous search.
- The mounted page index test seeds a long indexed object, runs the actual start and continuation methods, asserts visible results as they become available, rejects a replayed cursor and confirms the three final offsets. The ticket harness compiles the corresponding index methods with seeded placement collaborators. The full crate build and sealed browser journey remain pending.
- The synchronous index placement of a page and the existing cold synchronous Find/read paths still require separate resource work. This change bounds the interactive matcher and object loop, not page decoding or font measurement.

See [Find glyph geometry](find-glyph-geometry.md) for precise highlight provenance and [Unicode corpus baseline](PDF-UNICODE-WORD-DATA-ORACLE.md) for the later whole-word feature.

The existing 200,000-character repeated-prefix Rust test was still calling unstable str::as_str through the shared hit address. Its exact extracted test failed with E0658 in 113829709Z-5611-n4yt6l, then passed with the stable borrow in 113837066Z-7678-1vsl8h.
