# Pane overlay restoration

Restored the shared PaneOverlay used by graph and map from the existing consumers and map interaction expectations. It keeps pane-relative anchor variables, hides absent or negative positions, exposes passive and interactive modes, provides above/below/center/above-start placement and mounts a shared-border frame inside the anchored pane. The requested retained cut and other local replicas had no copy.

Language-neutral placement vectors passed against SQLite (1 test, 12 assertions). A mounted map test was requested through repo test-file but remained queued for more than two minutes and was cancelled; mounted behavior is not yet verified. No whole build was started.
