# Retained diagnostic owner gap

Native Cargo log `cargo-artifacts-HqGZfI.log` reports unresolved `ListDeltaView`, three retained diagnostic exports and two consequent `D::Patch` errors. The coordinator owns the list-delta slice; this note covers the diagnostic slice.

Live diagnostic owner SHA-256 `88313f6ee23c22d60f301126e088bb5dc09311d869c3fbef19f2cf16e714d533` matches retained cut c1e7d98ee5f9. It exposes fixed text and original/literal/u32 targets only. Meanwhile retained facade and tests expect `RetainedDiagnosticList`, `RetainedDiagnosticPart`, `TextReadView` and dynamic target forms. Other available cuts 8520467fef88 and 6a46ab3cb5ca also contain the fixed owner; Git history search of the exact source found no former dynamic implementation.

Existing tests in `⚠️diagnostic/🧪️tests/📋️targets`, `🪧️details`, and `🧩️parts` specify incremental, charged list collection and dynamic messages with exact quote denial, cancellation, recovery and reverse retirement. Source inspection `20261220T100347780Z-32535-kfs7jl` and `20261220T100409276Z-33562-i0r55p` shows this requires a new state machine integrated with the present ownership, not a visibility fix. Removing exports would break actual `🔎️selection-index/📨️messages` callers. A complete, independently verified implementation remains outstanding; no production files were changed.
