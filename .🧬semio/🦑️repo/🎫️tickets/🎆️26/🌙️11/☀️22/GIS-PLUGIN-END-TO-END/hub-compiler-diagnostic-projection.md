# Hub compiler diagnostic projection — 2026-12-03

## Evidence

The complete captured Cargo log .cache/b/r/m/u/l/q369692/semio-cargo-logs/cargo-artifacts-hHYiHI.log has 89,682 nonempty-terminated rows: E0432 at line 88,765; E0308 at 89,326 and 89,339; and the final compiler summary at 89,681. The two E0308 blocks are hundreds of lines before the newest-200 tail. The default live budget is 200 rows, so none of these error blocks were live-forwarded.

BoundedDiagnosticsV1 in 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🟦️.ts:464 saves only the first hidden error block and a rolling newest-200-line tail. Its first-error collector stops permanently at the first blank row, and never starts another block. The resulting projection can include the first error plus warning-heavy tail while omitting both later actual primary errors. The class still records the first compiler error as failureReason. compilerMessage at line 487 already has each structured JSON compiler message and its rendered diagnostic before splitting it into lines. Cargo stderr also enters through line(), so both paths matter.

Existing cases: 🧪️tests/diagnostics.test.ts tests single JSON error attribution; 🧪️tests/🟦️.ts:401 tests failure reason and lines 411–433 test first/live/newest bounds and logging. The present code has no multi-error priority capture; no evidence in this file that another participant has already addressed it.

## Small bounded projection

Keep live forwarding and the existing failure reason unchanged. Retain several distinct hidden primary compiler error blocks in source order under a single fixed error-line budget (and preferably fixed byte budget), followed by an independently bounded newest tail. Prefer numbered primary errors over warning lines and Cargo terminal summaries. Preserve whole error blocks when they fit; cap individual oversized blocks with an explicit truncation indicator, ensure a large early block cannot consume every slot, and deduplicate by stream position when a retained block overlaps the tail. Numbered error headers and their attached location/source/help must stay together, including blank lines internal to structured rendered messages. JSON compilerMessage gives reliable whole-block boundaries; stderr needs a bounded state machine ending at the next top-level diagnostic header or an actual stream boundary, rather than the first empty line. Interleaving and colored headers must be covered; do not infer JSON block boundaries after separately forwarding each line.

Retain the complete log and existing hidden-count semantics, but note the current 128 MiB write cap: if hit, do not claim a complete log. This is separate from the selection defect and requires explicit accounting of truncation.

## Focused regression

Add language-neutral input/output vectors consumed by the existing diagnostics test, including the observed shape: large warning prefix, first E0432, hundreds of warnings, two E0308 blocks with source locations, warning-heavy final 200 lines and compiler summary. With default bounds assert all three primary headers and contextual lines are visible in order, warning tail stays bounded, and the full logged stream remains unchanged. Add oversized-block fairness, overlapping tail deduplication, ANSI headers, blank lines within a rendered JSON block, unstructured stderr, zero live budget, successful finish, log-write failure and cap labeling. Verify the fixture output against an independent simple offline oracle that groups predefined test blocks and applies the declared budget. No code change or build was performed in this audit.

## Implemented and checked

Added a hidden-error capture bounded by the existing newest-line allowance, eight blocks and 25 lines per block; a separate newest tail remains unchanged and overlap is deduplicated by original stream line. Structured compiler messages terminate their block explicitly; stderr captures stop at the next recognized diagnostic or Cargo status. Full-log writes and failureReason remain unchanged. The language-neutral fixture contains the actual three historical headers and first five context lines from the captured log. The new historical regression failed before the change, then all three focused Bun diagnostics tests passed (28 assertions), including oversized first-block fairness and tail overlap. No heavy build was run. Existing 128 MiB log-cap labeling remains outside this focused change.

## Independent projection check

The production formatter and an independent SQLite query over the same neutral sequence produced the same 218 selected lines and SHA-256 `6678d5acf2208c775a22a95bf5907bf2f4ea4566616618c1c27095a0d4e9dce5`. The selection includes all three historical error blocks in order and the latest 200 warnings. The localized hidden-line count is outside that data comparison.
