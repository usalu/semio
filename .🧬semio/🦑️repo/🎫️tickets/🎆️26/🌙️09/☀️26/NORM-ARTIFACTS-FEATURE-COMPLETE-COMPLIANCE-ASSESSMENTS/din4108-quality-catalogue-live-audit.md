# DIN 4108 Quality Catalogue Live Audit

At 18:03 UTC on 2026-12-10, the production catalogue imports `QUALITY_ENTRY` from the part 7 concept module and routes that ID to `Din4108AirtightnessPlans`. The concept module defines `PLAN_ENTRY`, but no `QUALITY_ENTRY`, so the import cannot resolve during Rust compilation. It also declares no quality module, returns only the plan entry and inputs, and evaluates only the plan.

The sibling `concept/✅️quality/🦀️.rs` contains the complete `DINL-02` entry, four input specifications, separate visual and measurement checks, and a TSV-driven shared-catalogue test, but no current concept module declaration includes it. A source scan for `QUALITY_ENTRY` found occurrences only in the top-level catalogue; the quality module identifies its entry with the literal `DINL-02`. This reproduces the defect at source level, not as a native compiler or test result.

The production repair must include the quality module using its native path, expose a `QUALITY_ENTRY` ID, add its entry and scoped inputs to the concept catalogue and vocabulary, and dispatch quality evaluation for that ID while retaining the existing plan logic. The existing quality test must be compiled and run through the repository-managed test route after admission is available. Adding only the missing constant would leave the feature absent and its test uncompiled.
