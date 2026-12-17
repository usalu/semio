# BIM Removal Policy

The checked-in descriptor now matches the authored policy for all three removals. The [portable fixture](bim-removal-policy.json) reproduced the old non-destructive flags, and Python and SQLite both confirmed the corrected destructive flag and approval rule. The fresh Semio gateway returned those same flags for all three capability descriptions.

The BIM editor declares `clearConditions`, `removeProperty`, and `removeClassification` as artifact commands. Their implementations remove stored conditions, properties, and classification assignments. The existing catalog long test audits raw source effects; effective policy inference does not replace explicit source declarations. The BIM manifest now marks those commands destructive alongside `deleteSelection`, which sets approval to `WhenDestructive`. A manifest regression checks each command. The existing test-file runner was started but is preparing a source snapshot; its outcome is pending.

The committed BIM component descriptor still records the three removals as non-destructive; `deleteSelection` is destructive. `clearSelection` only clears selection, so it remains unchanged. The component regeneration route is `repo components describe bim --profile prototype`; it is running, waiting on the project graph and host capacity, so no rebuilt descriptor has been validated yet.

The nine `gesture*` actions correspond exactly to the gesture key table. Their implementation changes the current window transient and writes no mutation, so their source declarations now explicitly identify them as input. A manifest and JSON serialization regression covers each key. The component descriptor currently omits their explicit audience.
