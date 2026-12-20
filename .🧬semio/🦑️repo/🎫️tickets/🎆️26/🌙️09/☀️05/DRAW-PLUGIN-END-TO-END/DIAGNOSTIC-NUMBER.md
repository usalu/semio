# Diagnostic Number Rendering

The retained diagnostic target now calls the current bounded `DiagnosticNumber::render` API. Formatting failure is converted to a typed invariant refusal, matching the slot renderer’s error category. The numeric value, retained authority bits, and two-stage rendering are unchanged.

The active Draw compile owns integration validation; no parallel Rust compile was started.
