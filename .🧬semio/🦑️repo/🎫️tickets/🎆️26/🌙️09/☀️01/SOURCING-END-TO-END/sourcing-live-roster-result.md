# Sourcing Live Roster

The read-only fixture `sourcing-live-roster.test.ts` loads the application provider's `✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🔣️.json`, points the actual production closure and snapshot-plan APIs at that generated output, and independently evaluates the catalog's dependency/topic edges in SQLite. On this run the Sourcing app is `s.sourcing.curation@1/*#editor`; production `boot`, production `full`, and the SQLite closure all equal `sourcing`, `sourcing-module-beams`, `sourcing-module-slabs`, and `sourcing-module-windows`.

The actual prototype snapshot plan returned these package/workspace pairs:

| Component package | Cargo workspace manifest |
| --- | --- |
| `semio-hub-sourcing-component` | `🌎️hub/Cargo.toml` |
| `semio-s-plugin-sourcing-beams-component` | `✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/🪵️beams/Cargo.toml` |
| `semio-s-plugin-sourcing-slabs-component` | `✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/🧱️slabs/Cargo.toml` |
| `semio-s-plugin-sourcing-windows-component` | `✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/🪟️windows/Cargo.toml` |

SQLite independently compared package names and component manifest paths to the generated rows; Bun's TOML parser verified the names in all four actual manifests. The plugin and playground projection hashes were respectively `50b04c8e38e9f0ee7968b27ac4f6d8d5c6393fb42b4cb109828e7e03a00d5db1` and `9452a8543eb1694560f6f51a896c46d76a2f5157081b07fbfd963d48b85d5ba3`, unchanged across the observation. The final focused run passed one test and 13 assertions through `repo tools exec --light bun -- test` in 9.15 seconds.

This is live-tree catalog and plan evidence. It does not check catalog receipt freshness, freeze the rest of the changing workspace, capture a real issued cut, seal the plan under preparation custody, establish singleton independence, or produce browser completion evidence. The existing authentic sealed-cut fixture uses a miniature workspace, not this Sourcing catalog. A genuine captured Sourcing selection and plan remain required inside the issued cut callback, followed by real completed producers. An initial probe mistakenly read the framework's intentionally empty generic projection; the corrected fixture uses the selected application provider and did not generate or modify a catalog.
