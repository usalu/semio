# Stock CSV checkpoint language — 29 December

The authored funded stock CSV owner captured snapshot and sort order in its replay checkpoint, but did not capture language. Restoring an English checkpoint into German (or conversely) could replay the same progress under different labels, text ordering, filename and notice language. The checkpoint contract now carries an explicit language byte and rejects a different output language before restoring any state.

The neutral schema defines the 42-byte wire shape and the fixture covers both languages, all sort orders, mismatches and invalid language. The independent Ajv and Node Buffer oracle validated 14 fixture cases. Rust tests were added for restore and emitted bytes but have not run: native compilation remains under the shared capacity constraint.

The paid `StockCsvRun` is an authored prerequisite, not yet connected to `TransferWork`, the live editor command, the tool factory, or Pool. This change does not claim that a user can export stock yet. The obsolete `TransferWork` stock path still clones and sorts all stock; it must not be mounted as a paid export.
