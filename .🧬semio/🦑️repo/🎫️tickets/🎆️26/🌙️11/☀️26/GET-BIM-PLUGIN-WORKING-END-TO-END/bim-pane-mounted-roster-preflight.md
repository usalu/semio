# Disabled mounted-pane roster preflight

The isolated overlay `🗑️generated/bim-pane-mounted-roster-preflight-stage/review.json` has SHA-256 `349f985134319994b0bbeb6aa1c8cca3082f3ad549418a9121c9596e85e82462`. It follows the disabled owned-input custody and retirement stages.

The candidate pins its input owner so the retained window-id bytes cannot move while the existing SurfaceWindowLeaseCursor tracks their pointer. Each bounded unit checks the current NativeCloseKey and exact app cell, obtains the app lock, rechecks the key, consumes the retained grant and fuel, and advances the mounted roster lease or one byte of the independently retained window id/kind comparison. The lease verifies the global roster, one mounted slot and its view, and registry version. Missing, duplicate, stale, wrong-kind, cancelled or foreign cases deny. The pinned discard makes the cursor permanently unusable before the retained input can be reused.

A ready preflight proves only the currently mounted native roster. It does not authenticate Worker committed-mount/retire ordering, provide a terminal receipt, or make the WIT event acceptable. Retire after the roster is already removed is denied rather than inferred. The seam gate remains false and no caller or WIT ingress is enabled. The pin projection relies on the private owner never moving its retained fact while the cursor is usable; this invariant and actual scheduler pinning must be proven in native tests before selection.

Source parsing, parent-cursor assertions and SQLite vectors test the disabled control flow, not Rust type checking or actual scheduling.
