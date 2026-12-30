# Worksheet part selection recovery

The vocabulary module referenced a missing allocator and the mutation unit test referenced a missing language-neutral fixture. No committed source was found in the read-only Git history. The existing canonical slot rule chooses the first positive ordinal whose exact path is absent, relative to the workbook directory.

The restored allocator scans the workbook directory and each candidate path under a caller-provided work budget, reuses the ordinal cursor, initializes and fills caller-owned bitmap words, and searches those words for the first vacancy. It checks retained source and scratch identity between turns, refuses insufficient scratch and overflow, and preserves its result on zero-grant polls.

A standalone Rust harness passed all fixture cases with grants 1, 2, 7, 64 and usize::MAX, including too-small scratch, zero-grant polling, duplicate names, malformed paths and a 65-entry bitmap boundary. The independent set oracle and openpyxl 3.1.5 three-sheet ZIP check passed. A workspace Cargo test was not run; central validation is owned by the parent task.
