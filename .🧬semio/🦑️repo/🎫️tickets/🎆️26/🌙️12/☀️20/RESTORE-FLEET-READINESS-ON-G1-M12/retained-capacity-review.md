# Retained Capacity Review

The m04 retained `footprint-sample.rs` and current file define the same three sample variants and identical `from_attempt` and `attributable` match logic. The current version widens `attributable` visibility from parent-only to public and changes formatting and documentation. This source comparison does not replace the pending native tests.

The m07 retained capacity selection test checks the `hold` result of `warden_holds` against the same fixture. The current test checks `warden_admission(...).hold`, adds checks for held-subject count and projected host, uses the current imported `FootprintSample`, and includes an additional final-tick test. This preserves the visible fixture assertion but the replacement function and native suite have not been independently proven equivalent to the retained implementation. Neither retained file was modified.
