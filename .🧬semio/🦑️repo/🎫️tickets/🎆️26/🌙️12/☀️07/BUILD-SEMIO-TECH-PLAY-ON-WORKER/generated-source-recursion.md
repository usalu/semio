# Generated Source Recursion

An orphan native Cargo process repeatedly selected the UI contract generator, whose script started the same Cargo compilation. The direct generated-source script route does not carry the task-project marker used to avoid task-nested preparation.

The native generated-source preparation now passes a bounded, schema-defined ancestry of producer IDs to each child. A nested request skips the producer currently executing while retaining other producers in its selected Cargo dependency closure. An indirect cycle reaching an earlier producer is refused in English and German; invalid and oversized ancestry is refused. The existing native Cargo bridge preserves this environment value.

Language-neutral fixture vectors exercise self-exclusion, unrelated producers and an indirect cycle. The Rust preparation test also checks child environment propagation and malformed ancestry. Focused `repo test-rust` run `20261208T141108204Z-16177-baz659` could not compile: the installed native repo refused the checkout's newer Cargo contract. Focused bridge run `20261208T141157722Z-18130-elk2qz` passed 10 tests and 36 assertions, including the ancestry environment vector. The native Rust change remains unverified until a current native command can run its focused tests.
