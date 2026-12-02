# XLSX Native Model Regressions

The managed native suite on snapshot `3e1744d3452c` built both registered test targets. The array creation law passed. The model suite passed 30 of 32 tests and exited 101. The two failures were fixture honesty and the logical construction fixture's shared string with significant surrounding spaces.

The XLSX constructor now adds `xml:space="preserve"` to shared and inline text with literal XML whitespace at either edge. The editor uses the same rule for new text elements and for the rich text element receiving replaced content. Ordinary values such as the demo's `Name`, `Score` and `Alice` omit the attribute. The current-source constructor harness assembled an XLSX package with the emitted shared and inline XML. OpenPyXL and Python Calamine read back the exact leading and trailing spaces, tabs, line feeds, nonbreaking spaces and ordinary strings. The actual shared text editing harness passed both namespaces. One registered test uses Rust Calamine 0.36.1, whose local pinned source confirms its `t` reader only preserves edge XML whitespace when the attribute is set. The started native retry captured snapshot `e5badf872575` and still needs to finish.

The demo DSL and pack fixtures were regenerated using the pinned native codecs. Only four unnecessary whitespace declarations were removed. The checked XLSX example retains the same projected string values. See [fixture evidence](xlsx-fixture-honesty-audit.md) and [construction harness](audit-xlsx-construction-space.py).

The first partitioned Office iteration exited 1 during its native descriptor prerequisite with Rust E0428 from two definitions of `NativeReadinessInterruption`. A concurrent source repair left one definition with the two live variants, and the focused repository limits check passed. The normal component build was started again with browser replay chained to publication. It had not produced a new guest at the latest check.

## Focused native construction replay

The complete live construction module and whitespace helper were linked with the already compiled pinned XLSX model and base codec crates and Rust Calamine 0.36.1. The checks from the previously failing construction law passed, including worksheet values and formulas, projected authority, XLSX encode/decode equality, and DSL and pack round trips. The full current-source rebuild and test suite remain required. See [native construction evidence](xlsx-current-construction-verification.md).

The companion fixture-honesty replay also passed all four pinned-native assertions against the current committed files using the live demo and constructor, the live whitespace helper, and previously compiled codecs. It verified parse/decode equality and exact re-encoding for both DSL and pack. See [fixture-honesty evidence](xlsx-fixture-honesty-audit.md). Both managed retry handles remained live at the last poll.

## Current test snapshot source and fixture comparison

The managed native run on snapshot 21ed4e546991 resolves its Cargo units under the sealed repo-2 lane. A streamed SHA-256 comparison matched 518 live files to that lane, with no changed or missing paths. The selection covers XLSX Rust sources, Cargo manifests and workbook fixture inputs across its artifact tree, plus the shared XML and list-delta sources required by the browser source witness. This confirms those test inputs are current at this sample. The native suites have yet to report their results.

## Both native suites passed

The managed Cargo run exited 0 on snapshot 21ed4e546991. Array creation passed all 6 tests, covering retained vacancy and formula validation, cold parity, and independent creation and undo. Model laws passed all 33 tests, including the previous fixture honesty and logical construction failures, current sparse XML staging rollback, and the independent Calamine and OpenPyXL checks. The command reported unrelated live-file changes and bound its result to that sealed snapshot. These suites do not build the browser guest descriptor.
