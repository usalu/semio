# Compound natural-file suffixes

Natural-file declarations accept dot-prefixed ASCII alphanumeric segments, including .layout.json and .sia.zip. The Rust planner picks the longest declared suffix case-insensitively, preserves MIME fallback, and validates picked path components as the TypeScript sender does. The WGPU Open/Save declaration guard uses the same suffix predicate.

The shared JSON fixture covers compound and single suffix precedence, uppercase names, nested picked paths, a suffix-only name, and invalid path rejection. The TypeScript suite passed all 7 tests. A small offline Cargo harness compiled the actual natural-file module with framework-shaped stubs and passed its shared-fixture and compound-declaration tests (2 tests). The full renderer and WGPU host were not compiled; the harness does not validate their framework integration. Its inputs are retained in suffix-harness; generate its Cargo.lock offline before repeating the --lib test.
