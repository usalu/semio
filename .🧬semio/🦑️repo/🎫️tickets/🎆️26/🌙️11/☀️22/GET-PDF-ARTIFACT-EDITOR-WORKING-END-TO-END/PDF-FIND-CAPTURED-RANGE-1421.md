# Original text range for a Find match

The PDF search kernel now exposes `FindPattern::range_at`. It returns the original UTF-8 start and end for a match at an exact original byte offset. It stops at that match or once it has passed the requested offset. The single-hit replacement path uses the same lookup, while Replace All keeps its streaming visitor.

Eight language-neutral vectors cover exact offsets, interior bytes, lowercase expansion, combining marks, Greek, and a long multibyte prefix. The independent Python oracle passed all eight. Six Node streaming checks also passed, covering 232,050 match cases and 818,075 replacement cases along with source checks. The exact extracted Rust kernel and these eight fixture calls passed pinned compiler type-checking with code generation disabled. The complete search source passed the pinned crate-root parser.

The interval can feed a future captured Replace command. The displayed operation and scoped window still need to reach the worker with exact ownership and the expected original text. This change does not add that route. The historical replacement harness was re-anchored to the current kernel. With the original content-operations fixture, preparation emitted all ten exact Rust calls in check-only mode.
