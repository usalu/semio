# Bitmap Solver Browser Audit

The added step 106 is appended after the base scenario order. It only submits Change Solver and verifies a History label. The base Fill, revision/refill and reload steps have already run, so this test does not show the chosen solver affects a subsequent Fill or survives a subsequent reload. Run a public Fill and reconnect after the edit, and verify persisted settings through an authoritative witness if those outcomes are required.

The `change-solver` field IDs and English/German History labels match the current Bitmap action and mutation declarations. No browser execution was performed in this audit.

The current scenario schedules 106 between authoring step 101 and Fill step 102, then reconnects the archive in 103. Reconnect compares the visible pre-reload History including the solver edit with the opened archive’s History. See [the follow-up static audit](bitmap-browser-solver-audit.md) for the exact form and order. The SQLite and retained snapshot tests cover the stored solver fields directly.
