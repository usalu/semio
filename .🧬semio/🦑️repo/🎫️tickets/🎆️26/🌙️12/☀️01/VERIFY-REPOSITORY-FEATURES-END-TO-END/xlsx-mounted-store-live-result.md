# Mounted XLSX scalar Store verification

The Base integration target `mounted_store` ran exactly one test, `mounted_xlsx_fixture_scalar_smoke`, and exited successfully. It used the real registered mounted App and Store with the neutral 64-sheet fixture, authorized a scalar edit on the last sheet, settled and acknowledged the operation, verified one history mutation, and read the exported value with Calamine. Cargo reported the test passed in 0.39 seconds after its managed compile.

The build is bound to source snapshot `c971c012a6e7`. The current worksheet Cancel renderer and retained revision changes came later. A fresh managed run of `worksheet_progress_renders_exact_cancellation_identity` has started and completed no test yet. The evidence here establishes the older-source Base scalar path. The current profiles, mounted array cancellation, durable Office browser replay and authenticated Hub matrix remain open.
