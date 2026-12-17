# Browser Acceptance Cache Check

No TCP listener was present on this machine, including the runbook playground port 6302. The browser publication directory `.cache/b/p/m/browser/prototype/modules/🏬️bim` is absent, and a search of the Rust cache found no retained BIM component wasm. Cargo provenance receipts remain under `.cache/b/r/m/b/p/semio-cargo-provenance`, but cannot independently serve the application or satisfy the publication checks. The earlier acceptance evidence was already deleted.

The acceptance runner reserves 3072 MiB for each browser scenario, except 2048 MiB for demo-edited. The earlier resource report records approximately 5 GiB Rust image use for the release build. A fresh publication and server are required before the runner can verify current source and all formats. Coordinating the release build with the concurrent native model test avoids competing for the same resources.
