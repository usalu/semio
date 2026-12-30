# Spatial table projection

Part and target table counts previously scanned all displayed or committed placements once per inventory row. They now aggregate counts in one pass into ordered maps and retain distinct physical target copies. Part counts still use the displayed solver rows; target counts still use committed rows. Geometry, selection identities and row order are unchanged. Complexity changes from repeated inventory-by-placement scans to one pass plus map operations.

Language-neutral `table-counts.json` covers repeated target copies and unused inventory; an independent SQLite aggregation and source checks pass. Table and unit test parse checks pass; the native unit test remains unrun.

Keyboard audit: nudge and rotation emit unguarded `MovePlacements` based on displayed solver rows. Pin uses `ChangePlacement`, but its expected row is current head, so a stale solver pose may still replace a peer edit already incorporated into that head. Correct conflict handling requires preserving and comparing the solver baseline for each row, and gesture/selection rebind behavior; replacing the mutation alone would not resolve that race. No active solver behavior was changed in this batch.
