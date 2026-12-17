# Native schema resident settlement

The frozen `95e42e3e606c` schema and walk files matched the live checkout before editing. The compile failure came from an orphan `metadata` field referencing the removed `drive::Settlement` type. The field was initialized only to `None` and never written; its selection and close guards were unreachable. The field and those guards were removed. The current matcher continues to select metadata work from the resident key acknowledgement, and the typed drive continues to perform and authenticate the original Source Post and completion.

The existing Source-funded close test now also asserts the actual initial `KeyBirth` selection before and after denied close. Pinned rustfmt parsed the module tree, but native type-check and Rust execution remain pending. A ticket-local neutral fixture passed eight resident-selection cases against independent SQLite and Ajv schema validation; it checks the decision table rather than executing the Rust owner. No build was started.

A separate pre-existing audit concern remains in `🎛️drive.rs`: its metadata routine logs `TFXERR` and unconditionally forgets local Source/work/receipt options even on error. This narrow removal did not change that separate error-custody path.
