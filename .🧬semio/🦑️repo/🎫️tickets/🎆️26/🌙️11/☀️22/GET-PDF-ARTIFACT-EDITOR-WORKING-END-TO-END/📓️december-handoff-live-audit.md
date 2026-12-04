# December 1 Handoff: Live Diagnostic Audit

The handoff lists `CLOSE_BATCH_DIAG`, cleanup-pump `mark`, the `close_diagnostic` ledger print, lifecycle-store `zmark` and disposal/store gates, controlled-retirement work/engine gate prints, and job `DBG_POST_ON`/`dbg_post_take` for cleanup. Case-insensitive live source searches of framework Rust modules and the OS product sources found none of those exact markers. The mounted owner, cleanup pumps, plugin-app close diagnostic, lifecycle stores, controlled engine, and job context were inspected directly. There are no matching temporary ranges to remove. The current `close_diagnostic` at `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs:404` returns diagnostic text; it does not print the retired ledger.

One separate live trace remains at `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/📥️staging/♻️reactor-lifecycle/🧯️cleanup-pumps/🦀️.rs:168`: its `[TRACE]` print at line 183 runs only when `runtime_diagnostics_enabled()` and elapsed time is at least 2 ms. The framework defines this as an intentional opt-in performance switch, off by default (`🧰️framework/🔨️modules/⏱️trace/📏️ceilings-and-diagnostics/🦀️.rs:73`). It is not one of the removed handoff probes.

The clone-source manifest (`🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/Cargo.toml`) declares 262,144 bytes and 32 files. A read-only recursive census following explicit Rust `#[path]` declarations with `cfg(test)` modules included found 18 files, 288,515 bytes: 26,371 over the byte bound, under the file bound. This is a conservative neutral path census, not a Cargo or source-admission verdict; no Cargo was run.

## Clone-source law ownership carve

Four unchanged test modules (query, header, retain and work) now run from the explicit `source-laws` integration target, using the existing source-law bank and public source owner exports. The private lease-owner custody laws stay in the unit target. The manifest adds no dependency, and no production API visibility or lockfile changes were made.

The language-neutral recursive `#[path]` census measured unit target **14 files / 255,459 bytes** and integration target **6 files / 53,235 bytes**, within 32 files / 262,144 bytes each. The census and independent tree-sitter parser tests pass: 2 tests, 12 assertions. The parser covers the new wrapper and all four unchanged law files; it cannot parse pre-existing GAT syntax in the shared law bank, which awaits Rust compilation. Cargo was not run.

## Compiler-reader correction

The managed `a8c3e0c426b6` run rejected the earlier unit split. The lexical `#[path]` census omitted embedded `include_str!` inputs; the actual `readRustSourceClosureV1` measured 19 files / 264,157 bytes for the unit target and 15 / 64,107 for `source-laws`. The neutral regression now calls the same reader with the macOS/aarch64 test cfg and includes embedded fixtures.

The unchanged public source-admission laws were moved from their unit registration to the existing `source-laws` integration root. With the actual reader, the unit target now measures **16 files / 249,514 bytes**, 12,630 below the 262,144-byte bound; `source-laws` measures **16 files / 75,582 bytes**. Both stay below 32 files and at least 5 KiB below the byte cap. The test corpus, assertions, manifest, dependencies and locks are unchanged. The real-reader and independent-parser regression failed before the move and now passes 3 tests / 20 assertions. No Cargo was launched.
