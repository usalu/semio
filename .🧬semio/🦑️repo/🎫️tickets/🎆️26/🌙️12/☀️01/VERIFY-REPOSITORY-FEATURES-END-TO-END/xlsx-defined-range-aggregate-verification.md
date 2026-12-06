# XLSX Defined Range Aggregate Verification

Named expressions now return an operand that retains an area through aliases. Scalar contexts dereference that operand, while aggregate functions retain reference-specific coercion. Existing scope selection, stable-expression filtering, and recursive-name detection remain in use.

The neutral defined-ranges fixture covers an absolute range, SUM and COUNT, an alias, local shadowing, a numeric-looking text cell, and scalar names. `check-xlsx-defined-ranges-oracle.py` passed all eight values using LibreOffice and OpenPyXL. A unit case also covers cyclic and relative names remaining unresolved.

The focused real-module harness and the existing 3-D and whole-range harness were attempted together with a 256 MB repository capacity grant, but the run remained queued for more than 64 seconds due to swap pressure and was cancelled. No Rust execution result is claimed.

## Browser Replay

`xlsx-replay.py --case named-ranges` selects both Strict and Transitional sequentially. The input package uses the neutral defined-range fixture; the editor changes Inputs!A1 from 2 to 4, saves, opens the saved file, and checks the edited cell. The independent package witness checks every stored formula and cache plus the workbook names and sheet-local shadowing. It checks SUM(Rates)=7, COUNT(Rates)=2, SUM(Alias)=7, COUNT(TextCell)=0, SUM(Scalar)=7, TextCell+1=43, global SUM(Choice)=4 and local SUM(Choice)=3.

LibreOffice and OpenPyXL independently confirmed all eight post-edit values. Both authored inputs passed their ECMA XML schemas and before-state package checks. The after-state package checker accepted a synthetic matching package and rejected the unedited stale caches in both profiles. The replay dry run selected the case for both profiles.

Browser verdict: **pending** fresh Office publication and an actual managed Chromium run. No browser execution or saved editor output is claimed here.

## Focused Rust retry

A new managed 256 MB grant ran two source-bound harnesses using the current production Rust calculator and its supporting modules. The defined-reference fixture passed all eight values. The previous suite passed 12 sheet-span calculations, two Unicode qualifiers, four whole-range calculations and eight sheet-move assertions. The retry exited 0 and wrote `🗑️generated/xlsx-defined-ranges-native-retry.log`. This compiles and executes the calculator against a shaped workbook model. The registered full Cargo test and actual browser save/reopen still require their own verdicts.
