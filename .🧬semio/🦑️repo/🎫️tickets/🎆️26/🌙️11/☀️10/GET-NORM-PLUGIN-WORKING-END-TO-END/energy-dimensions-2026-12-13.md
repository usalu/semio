# Energy quantity dimensions — 2026-12-13

## Scope and contract

Compliance Energy is absolute joules, displayed as kWh; EnergyPerArea is joules per square metre, displayed as MJ/m². PowerPerPerson is watts per person, displayed as kWh/(person·a) using the existing unit catalogue's 31,557,600-second year. The explicit energy_kwh constructor converts kWh to joules. Energy and per-area energy are not interchangeable. DIN 18599 energy checks convert kWh inputs; its per-person DHW remedy uses its own dimensional kind. EN 1991 fire-load quantities, remedies and scene scalar are J/m²; impact remains J. Structural-scene kinds and VDI schema, Rust/TypeScript SQLite codecs, neutral choices and graph mapping reflect the added dimensional kinds.

DIN 18599 snapshot DHW fields retain their documented kWh/a or kWh/(person·a) numeric storage. The DIN family supplies a path-bound SI-to-snapshot conversion, used for both live remedy preview and retained apply; apply resolves a typed whole-DHW mutation without changing ordinary setField. Rust tests were added for SI vectors, formatting and three preview/retained mapping cases.

## Evidence and limits

- Independent SQLite arithmetic run 20261213T033451579Z-30206-w9xaad: 2.5 kWh = 9,000,000 J; 3 MJ/m² = 3,000,000 J/m²; 8.766 kWh/(person·a) = 1 W/person.
- VDI SQLite/schema suite run 20261213T033933938Z-33660-8pv9el passed 112 tests, including enum identity through independent SQLite and JSON schema; snapshot dff1206941c3.
- Rust compilation and the added Rust tests have not run, because the task forbids a heavy build under the current disk gate. Managed rustfmt attempt 20261213T033939420Z-33752-dgyf7x failed because that stable toolchain has no rustfmt component. This is not a Rust type-check or end-to-end remedy proof. Execute the focused compliance, app-surface, DIN editor and EN1991 scene tests once the owner admits capacity; verify the live replica has retained the whole cohort before invoking.
- The generic standalone apply_remedy_edit test utility assumes SI snapshot fields and is not the DIN-specific retained command. A mounted preview and apply acceptance case should be run to establish actual end-to-end operation, alongside the targeted Rust tests.
