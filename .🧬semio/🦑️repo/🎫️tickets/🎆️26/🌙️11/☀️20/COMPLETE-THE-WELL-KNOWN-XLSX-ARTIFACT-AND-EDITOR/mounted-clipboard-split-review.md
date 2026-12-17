# Mounted clipboard test target split

The isolated candidate `🗑️generated/mounted-clipboard-split/inputs.json` is sealed against the current bcf783 source. No source was changed in bcf783 or the live tree. Apply the four recorded candidate files only after checking each preimage and verifying that both new paths are absent; verify the unchanged clipboard source digest too. The mixed native test in the bcf predecessor is retained in the same `clipboard.rs` and fixture-relative paths remain unchanged.

The original shared mounted fixture is extracted verbatim into `harness.rs`, included by both roots. The original `mounted_store` root stops declaring `clipboard`; the new `mounted_clipboard` root declares the same file via its exact sibling path. All ten clipboard async tests, including `mounted_native_paste_mixed_vacancy_formula_one_history_edit`, remain present once across the targets. Replacing the include with the extracted harness and restoring the one module declaration reproduces the original mounted_store source byte-for-byte. There is no duplicated runtime or test implementation. Cargo package dependencies and the lockfile are unchanged.

The old root is 54,080 bytes before its additional test modules; the new compilation unit comprises a 175-byte target root, 6,860-byte shared fixture and 17,333-byte clipboard module rather than all unrelated mounted tests and modules. The existing mounted_store process remains untouched. A distinct Cargo test target also gives the scheduler its own observed target identity. This is a plausible compile-memory reduction, not a measured result: monomorphization and dependency costs remain, and the 4.9 GB historical reservation may require a new target-specific observation. No compilation or executed test is claimed.

Once an exclusive verified overlay is available, the focused repository command is:

`repo cargo --configuration=prototype --store=shared --parallelism=1 -- test --manifest-path <overlay>/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.toml --locked --package semio-s-artifact-stdio-xlsx-base --test mounted_clipboard mounted_native_paste_mixed_vacancy_formula_one_history_edit -- --test-threads=1 --nocapture`

Run the remaining `mounted_clipboard` cases and the existing `mounted_store` suite for full regression. The specific target path remains inside the existing mounted-store test directory, so `clipboard.rs` fixture includes continue to resolve to their original locations.
