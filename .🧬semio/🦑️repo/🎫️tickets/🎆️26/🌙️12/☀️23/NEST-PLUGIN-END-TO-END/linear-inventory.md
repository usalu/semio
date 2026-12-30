# Linear inventory

The document tree and selection topology enumerate the linear plan, including copies that do not fit. The inspector reports placement state and edits group quantity and segment endpoints. New groups start as one 100 mm segment; new copies retain the group geometry and are unpinned. Quantity reduction removes the highest copy IDs. Linear edits use the guarded ChangeLinear mutation.

A JSON fixture covers an overfull target, selection of an unplaced copy, group edits and refusal of invalid geometry. The repo test-file operation was cancelled after approximately 70 seconds without a result; compilation and execution remain unverified.
