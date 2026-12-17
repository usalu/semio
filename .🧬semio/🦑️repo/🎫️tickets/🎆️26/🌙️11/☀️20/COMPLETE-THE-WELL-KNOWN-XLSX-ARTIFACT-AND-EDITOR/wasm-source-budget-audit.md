# XLSX Wasm Source Budget Audit

The repository's `measureRustCrate` source-closure counter ran through `repo tools exec --light` for XLSX library manifests with a manually specified wasm32 target configuration and without test or feature flags. No scanned crate exceeded the hard limits of 32 files, 262,144 bytes, and 4,000 active lines. This is a source audit, not a build.

| Crate | Files | Bytes | Active lines |
| --- | ---: | ---: | ---: |
| Base editor | 22 | 208,719 | 3,304 |
| Strict | 12 | 63,001 | 1,037 |
| Transitional | 21 | 100,553 | 1,615 |
| Base commands | 22 | 261,526 | 3,927 |
| Base model | 28 | 248,973 | 4,000 |
| Base vocabulary | 23 | 205,596 | 3,990 |
| Base retained inverse | 18 | 253,242 | 3,874 |

The commands crate has 618 bytes of headroom. Its existing `array-preview.rs` accounts for 43,130 bytes and 574 active lines and is a candidate for extraction into a separate crate. Merely moving it to another module within the same crate would not reduce the source closure. The model crate is exactly at the line limit, and vocabulary has ten lines of headroom.

## Refactor recheck

After the workbook and clipboard refactor the same counter measured base model at 4,001 active lines, exceeding the hard cap. A subsequent forwarding-wrapper reduction was remeasured at **3,999 active lines, 249,198 bytes and 28 files**. This passes with one active line of headroom. The second all-XLSX scan found no other hard-cap violations.

Sparse paste now projects only requested coordinates, but `PreparedWorksheet::project_matching` still traverses the worksheet and preparation visits every cell to collect masters and validate values. It reduces materialized cells rather than making work proportional to the paste size. Regression cases include ragged text and blank clears, styled and shared-string cells, formulas with masters outside the projection, and partial or complete array overlap. The planner snapshots projected current values before applying unique target-coordinate mutations; a future cross-cell planner would need to revisit that assumption.

## Latest workspace scan

The canonical counter scanned 38 XLSX Rust library source closures. The base model is at 4,000 active lines and 249,334 bytes after first-physical-cell selection was added. Base commands is at 261,840 bytes. The base editor, worksheet edit, retained Store, worksheet foundation, vocabulary, retained inverse, and mutation crates fit.

The in-development reference-work crate is over the byte limit at 299,386 bytes across 22 files and 2,447 active lines. Its native operations need an acyclic crate split before this revision can meet the Wasm source gate. The source cut currently building for the browser was captured earlier and has its own source closure.

The applied split moves formula and worksheet inventory into the workbook-formulas crate through a path-only dependency. The next complete scan passed all 39 library crates. At that cut, reference-work was 170,012 bytes across 12 files, and workbook-formulas was 130,353 bytes across 11 files. Subsequent owned-driver work was also measured inside the hard limits. The base model and commands remain close to their respective line and byte limits.

## Fused viewport and exact quote recheck

The canonical wasm source counter passed all 39 library crates after the fused viewport traversal, clipboard source changes, ordered numeric sink, and current retained quote changes. The model's demonstration constructor was used only by integration tests and now lives with those fixtures. The model measures 28 files, 249,064 bytes and 3,971 active lines. The editor measures 23 files, 236,875 bytes and 3,786 lines. Commands remain at 261,840 bytes and retained Store at 260,802 bytes against the 262,144-byte ceiling. The reference-work library measures 15 files, 228,008 bytes and 2,337 active lines. This is a source-closure check; browser code generation and staging are in progress on the earlier frozen source cut.

A targeted recheck after moving the array anchor revision owner and adding its paid loan and snapshot alias also passed. Commands fell to 246,331 bytes across 21 files. Reference-work was 249,931 bytes across 17 files. The model remained below its line cap at 3,969 active lines. The worksheet-edit crate measured 258,492 bytes.


## Current Wasm source closure

The repository counter measured all 39 XLSX production library crates against actual `rustc --print cfg --target wasm32-wasip2`; all fit. The editor measured 23 files, 237,295 bytes and 3,790 lines. The model measured 28 files, 248,378 bytes and 3,969 lines. Calculation measured three files, 57,809 bytes and 1,107 lines. The owned workbook-formulas crate measured 12 files, 146,002 bytes and 960 lines. Reference-work measured 17 files, 249,947 bytes and 2,716 lines.

The repeatable `run-wasm-source-budget.py` check passed all 40 current XLSX libraries, including the new numeric journal owner. The mutation crate occupies all 32 source-file slots and measures 260,225 bytes against 262,144. The model measures 3,971 active lines against 4,000. The separate journal crate leaves space for its funded state-machine work independently of the mutation crate.

The later canonical sweep found 44 XLSX Rust libraries within the Wasip2 source limits, including the standalone viewport index, direct-work, range cache and numeric semantic packages. The model closure measured 28 files, 248,506 bytes and 3,982 active lines. Reference work measured 18 files, 260,207 bytes and 2,807 active lines. A scoped audit covered 1,312 source and fixture paths with a longest absolute UTF-16 length of 211. The package check measures admitted source size; typed native owner laws are tracked separately.

The current 49-library census passed after removing unused, cloning artifact-to-snapshot convenience code and an unused empty workbook alias. The declared XLSX artifact and the default snapshot construction remain testable on the existing model target. The Base model census was 248,897 bytes and 3,975 active lines.
