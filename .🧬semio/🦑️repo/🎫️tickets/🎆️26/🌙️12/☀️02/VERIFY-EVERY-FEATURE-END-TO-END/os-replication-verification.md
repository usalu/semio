# OS browser actor and replication checks

The repository tools runner executed the authored OS Vitest configuration scoped to the worker law suite from the OS TypeScript package directory. The run exited zero with 100 tests passed. It exercised the browser actor's document catch-up, pending mutation outbox, reconnect scheduling, local folder watch, directory requests, authority routing, and wire formats using the suite's controlled worker and socket fixtures.

The suite proves the actual worker paths under those fixtures. The Studio scenario still needs a live Hub, a browser and native clients, and independent users exercising disconnect and reconnect.

## Document channel and store replay laws

The five declared document-channel source files passed 24 Windows Bun tests and 2,227 assertions. They exercised archive load and merge, attached-port retirement and replacement, control and wire-receipt ordering, folder save scheduling, and serialized read-back. The authored cases use AJV validation, generated event sequences, and exact Rust-shared wire bytes.

The five declared store-oracle source files initially passed 29 tests and failed the semantic-preparation source witness because it expected the obsolete Rust demand signature. The corrected witness requires the explicit maximum-work argument on the Rust trait and verifies that the task passes it to the cursor. The independent SQLite currency law and retirement-demand witness still run. The whole selection then passed 30 tests and 8,535 assertions, including independent JSON Patch and XState checks. The matching Rust test, `cooperative_history_preparation_receipts_keep_each_physical_currency`, is running as a registered locked native Cargo request. These are source and wire laws. The actual Hub backup round has its own live acceptance target.
