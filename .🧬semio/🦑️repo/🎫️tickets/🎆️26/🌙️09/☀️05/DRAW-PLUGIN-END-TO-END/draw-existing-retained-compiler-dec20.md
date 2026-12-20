# Existing Retained Compiler Store

The release inspector imported a missing existing-store borrow. The compiler owner now borrows only its live retained store for the exact workspace, mode and Original, validates the existing store reservation, and rechecks storage around the consumer. It refuses absent, retired, foreign or mismatched custody before consumer access; source-cut validation remains at the release inspector.

The existing retained reuse path also now parents its inner operation to the incoming source control after proving it refines the retained store control. The prior route lost actual cut ancestry. Neutral SQLite refusal cases and real issued-control lineage tests passed (three tests); the live compiler module exposes the new function. No compiler or app was launched.
