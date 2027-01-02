# Exterior-wall infiltration authoring and release evidence

The EnergyPlus import browser scenario now selects the saved all-exterior infiltration in the actual artifact tree, switches its inspector to the exterior-wall method, and verifies method and rate undo and redo in English and German. It checks the localized metric label and that the number field offers a small enough increment for a realistic infiltration value. The final native JSON download must contain both original infiltration identities, the new wall-only basis on the edited row, the edited 0.00024 m³/(s·m²) rate, and the unchanged rate on the other wall-only row.

Browser acceptance receipt v34 requires each of the 24 explicit observations, including the supported imports and the separate Space-target and negative-rate notices. The requirement has one identity per observation and locale. The staging guard rejects v33.

The edited scenario loaded in `20270101T104212587Z-17770-bckh76`. The focused Bun test batch passed 54 tests and 891 assertions in `20270101T104243931Z-18396-4cuplv`, including independent airflow calculations, missing and forged report cases, scenario inventory, Pages accounting and timing checks. The actual staging command passed its isolated fixture and previous receipt refusal in `20270101T104212602Z-17771-fp3ivd`.

Native release session 11806 and the narrowed export law session 15297 remain queued at host memory admission. The positive browser observations and the exact installed-to-candidate upgrade still await a fresh compiled candidate. [Release run order](current-release-run-order.md)
