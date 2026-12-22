# XLSX: finished work missing from the live tree

2026-12-22. Static, read-only: no Cargo, no build, nothing run against the live code. "Passed" below is what a note recorded then, not a result of today. Line counts and file contents are from the live tree at the time of reading; other agents are editing it.

Paths:
- `X` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx`
- `B` = `X/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base`
- `P` = `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️20/COMPLETE-THE-WELL-KNOWN-XLSX-ARTIFACT-AND-EDITOR`
- `W1` = `P/🗑️generated/xlsx-coordinator-second-wave.tar.gz` (12-11)
- `W2` = `P/🗑️generated/xlsx-coordinator-dec12-0349.tar.gz` (471 members, recorded as checksum-verified)

**Do not delete `P/🗑️generated` yet.** For items 2 to 7 it holds the only copies found. CLAUDE.md's end-of-ticket cleanup would remove them.

## Ranked by user impact

| # | What a user loses | Confidence | Size |
|---|---|---|---|
| 1 | Long formula chains can exhaust the stack | high (code gone), medium (crash) | small to medium |
| 2 | Most number formats in the editor | high | medium |
| 3 | All number formats and formula results in the viewer | high | small after 2 |
| 4 | Bulk paste, cut and clear | high (known) | medium, staged |
| 5 | Locale-aware copy and paste, strict TSV | high (known) | small |
| 6 | Paid, cancellable `=A1:A3*2` range command | medium | medium |
| 7 | Scrolling and render cost on large workbooks | medium | medium to large |

### 1. Iterative formula dependency evaluation is not mounted

- **Lost:** a formula that refers forward to another formula, thousands deep, is evaluated by native recursion. Expected result is a stack overflow in the component (inference: depth limit not measured, nothing run). Chains that refer to earlier rows are memoised in order and are probably unaffected.
- **Live:** `B/🧬️schema/🧮️calculation/dependency-chain.rs` exists, but `🦀️.rs` there has no `mod dependency_chain`, and `formula_value` recurses through `scalar`. Fixtures `🧪️tests/🔬️unit/dependency-chain.json` and `general-chain.json` are present; `general-chain.rs` is mounted by no target.
- **Good version:** the mount and the call to `calculate_formula_chain` are in `W2` and in `P/🗑️generated/paste-calculation/exact/🦀️.rs` (the latter also carries a staged, unaccepted sparse overlay, so do not copy it whole). Laws `reverse_order_formula_chain_…` and `reverse_order_two_reference_chain_…` are only in the copies.
- **Accepted:** `P/codex-formula-cache-audit.md` (8,192 links, 43 then 44 laws passed, SQLite and LibreOffice agreed); `P/xlsx-readiness-frontier.md`.
- **Watch:** the live file has since been generalised (`Rule`, `Step`) and was edited for `PIVOTBY` on 12-22 (`calculation-review-2026-12-22.md`) although nothing compiles it. Git history never contains the mount.

### 2. Number formats

- **Lost:** custom date and time masks (`yyyy-mm-dd`, `dd.mm.yyyy hh:mm`, …), built-ins 11 to 13, 15 to 19, 37 to 40, 47, 48 (scientific, fractions, short dates, AM/PM, accounting negatives). Such cells show the raw number. Live supports only 1, 2, 3, 4, 9, 10, 14, 20, 21, 22, 45, 46. Styles are also resolved for the whole workbook per render, not just visible ones.
- **Live:** `B/🧬️schema/💡️inferences/🔢️number-format/🦀️.rs` (79 lines) and `display.rs`; `calendar.rs` is an orphan. Fixtures `custom-calendar.json`, `extended-display.json`, `sparse-styles.json` under `B/🧪️tests/🧫️fixtures/🔢️number-format` are referenced by no test.
- **Good version:** same path in `W1`/`W2` (504 lines, mounts `calendar`). Laws `custom_calendar_presentation_matches_libreoffice_fixture`, `number_format_window_resolves_only_referenced_base_fields` are in `W2` `B/✏️editor/🧪️tests/🔬️unit/🦀️.rs`.
- **Accepted:** `P/number-format-projection.md` (LibreOffice oracle for 22 built-in cases, 24 negative/scientific cases and 10 custom masks in en and de; Rust law passed; 49 libraries passed the source census).
- **Note:** the live package is split differently (`display.rs`, `cell-value.rs`, shared `format_canonical_number`). Merge into that shape; do not overwrite.

### 3. Read-only viewer presentation

- **Lost:** the viewer shows `=A1*3 (1,5)` where it showed the formatted result, ignores workbook styles, and does not spell booleans and empty caches as the editor does.
- **Live:** `B/👁️viewer/🦀️.rs` (`render_xlsx_cell_value`) and `B/👁️viewer/🎭️modes/👁️view/🪟️windows/🪟️main/🦀️.rs`. The live viewer test asserts the `=expr (cache)` form, so it matches the old behaviour.
- **Good version:** same two paths in `W2`; law `viewer_displays_styled_cached_cell_values_in_both_languages`.
- **Accepted:** `P/xlsx-cell-presentation.md`, "Read-only worksheet grid" (Base, Strict, Transitional; 12 viewer laws passed).
- **Note:** the live window uses a newer row API (`editable_table_window_row_at`). Port the formatting, not the file.

### 4. Bulk paste, cut and clear (already known)

See [bulk-paste.md](bulk-paste.md), including `SetNumericCells` never being emitted by the clipboard. Additional missing laws found here: five `…_paste_…_batch…` laws in `W2`/`replica-coordinator-pairs-0715`.

### 5. Clipboard locale and strict parsing (already known)

Accepted in `P/localized-clipboard.md` (32 native laws, Python CSV parity). Fixture `B/✏️editor/📋️clipboard/🧪️tests/🧫️fixtures/localized-text.json` is now referenced by nothing. German users pasting `1,5` get text.

### 6. Numeric range command

- **Lost:** `=A1:A3*2` as an array formula no longer goes through the paid path that publishes array and cache together with progress and cancellation. It presumably falls to general calculation (not verified), so the value may still be right.
- **Live:** `B/✏️editor/array-command-job.rs` (136 lines, was 266) and `array-creation-work.rs` (no range-cache phase). `🔢️numeric/range-expression.rs` is the earlier `Scanner`, used by nothing outside its test. `🧮️range-cache/🦀️.rs` is admission only (61 lines, was 307) while the orphan `prepare.rs` beside it imports `RangeCacheWork` and `RangeCacheCertificate`, which do not exist.
- **Good version:** those paths in `W2`.
- **Accepted:** `P/xlsx-readiness-frontier.md`, December 10 follow-up (creation and cache published atomically, live cancellation).
- **Why medium:** the 12-11 commit already lacks it, and I found no note either withdrawing or re-verifying it.

### 7. Worksheet preparation cost

- **Lost:** shared strings borrowed from XML instead of all copied per render, row-prefix pruning state, and style indices read while visiting cells (`SharedStringTable`, `VisibleRowPrefix`, `projected_cell_style_index`, `cell_with_shared_string`).
- **Live:** `B/🧬️schema/💡️inferences/📘️workbook/🦀️.rs` (`PreparedWorksheet.shared_strings: Vec<String>`) and `🧭️cell-address/🦀️.rs` (1,341 lines, was 1,430).
- **Good version:** same paths in `W2`; law `worksheet_window_borrows_validated_shared_string_entries` and the dense viewport laws.
- **Accepted:** frontier, December 10 (38 model laws). Speed effect not measured here.
- **Note:** items 2 and 3 as archived depend on parts of this.

## Could not decide

| Item | Why open |
|---|---|
| `X/🧪️tests/🔬️window-model-laws` shrank from 7 laws to 2 on 12-20 (lost: en/de coverage of every label, one purpose per window kind with exceptions, raw Source Apply path) | The pin really did become a viewer action that day, so the rewrite looks deliberate. Whether dropping the label law was intended is not recorded. |
| `TabSeparatedCursor` (byte-budgeted TSV parsing) | Parity verified (`P/clipboard-preflight-cursor.md`), but the note says it was never mounted in the paste job. No user difference shown. |
| Generalised dependency chain and `general-chain.rs` | Never mounted, no pass recorded. Item 1's accepted part covers direct references only. |
| Sparse post-edit calculation for reserved paste (`cell_overlay`) | Staged in an isolated overlay; its note says a managed native run was still needed. |
| 149-file array-close patch | Never applied; see [open-items-audit.md](open-items-audit.md). |
| Orphans under `✏️editor/🎯️direct-work`, `🧮️reference-work`, `📋️clipboard/{funded-*,paid-cell}.rs`, `🏭️store-preparation/handback-native.rs` | Stage modules of the paid ingress and Store work. I found no record that the app ever used them end to end. Not examined one by one. |
| `editor/🧪️tests/🔬️unit/grid-cell-fields.rs` (read a shared string once per cell) | Small; tied to items 2 and 7. |
| `B/🧪️tests/🔬️range-cache`, `🧮️workbook-formulas/🧪️tests/🔬️worksheet-discovery` | Orphan laws; the first belongs with item 6, the second may be superseded by the split crates. |

## Checked and not lost

- `✖️range-product` and `📊️conditional-aggregate` are dead: `🔎️criteria/aggregates.rs` replaced them and `criteria-aggregates.json` replaced the `countif`/`sums`/`averages` fixtures (now unreferenced).
- `set-numeric-cells` itself was rewritten on `canonical_edit`, with array refusal still tested.
- Array-creation fault helpers were replaced by the shell catalog notices (`integration-2026-12-20.md`).
- The `🔀️mutate-xlsx-ecma-376*` adapters are not Cargo targets by design (conformance runner).
- Hub `🗃️apps/📊️xlsx` has no orphaned Rust file. Hub composition was not compared further.

## Why it happened (unproven)

The notes point to replica divergence more than to a plain old-over-new overwrite: this machine's origin was retired by the coordinator for a stale-base write hazard (`P/coordinator-convergence-dec13.md`), 40 XLSX files then differed between local and coordinator, and the three-way previews "were not applied, compiled, or published". The coordinator snapshots contain features that no commit ever held. Later verification (`rust-tests.md`, browser runs) ran the reduced tree, so their passes do not cover these items.

## Method and limits

- Followed `mod`, `#[path]`, `include!` and Cargo targets from every XLSX and Hub composition manifest.
- Compared test names across 12 commits, and test and symbol names in ticket copies and tarballs against the whole tree. A feature rewritten under the same names, or changed only inside a function, is invisible to this. Only the XLSX tickets of 11-20, 12-06, 12-14 and 12-21 were scanned.
- TypeScript was not compared symbol by symbol.
