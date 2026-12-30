# SQLite format-step restoration

Preview run 20261227T043030693Z-99465-0wcy9r reached Cargo and failed before its six selected tests because sqlite-snapshot/🏛️model/🪜️format-steps/🦀️.rs was missing. The live TypeScript implementation in sqlite-snapshot/🟦️.ts:338 defines the authored additive-step contract: retain released table/column affinity and nullability, expand old rows with NULL, refuse newer formats, and write the oldest step that retains content. A Rust implementation now follows that contract, uses full SQLite affinity in both model and controlled transfer parser, bounds projections, and borrows the common one-step result.

The shared neutral fixture passes the TypeScript implementation, Ajv schema and SQLite oracle (20261227T064831707Z-40225-ds70zu). Focused Rust test 20261227T065019925Z-59471-g1dc2v has admitted and is compiling dependencies; there is no Rust verdict yet. The broader preview selectors have not been retried.

The model compiled successfully in 20261227T065019925Z-59471-g1dc2v, but the selected test name omitted the crate's component module and matched zero tests, so this is not a test pass. Correct exact selectors for both the neutral round-trip and refusal/budget cases were submitted in 20261227T070311134Z-54369-hh4r5w.

The managed Cargo run produced the current model test executable after the implementation, model, and shared fixture. The ticket-local lightweight runner verified these source timestamps, listed the tests, and ran both exact format-step tests: **2 passed**, receipt `20261227T071744070Z-19837-r17is6`. The redundant queued Cargo retry was canceled before admission. This validates the model tests; it does not establish a release build or transfer-crate compilation.
