# Signed Evidence Declaration

The scoped signed fixture typecheck reported TS7016 for `evidence.mjs`. The adjacent `evidence.d.mts` now declares the real seven input fields and the schema-backed evidence result, including optional canvas digest and sample hashes. The JavaScript owner remains unchanged for Node interoperability.

The existing schema-validated runtime test passed one test and 13 assertions. The managed `repo typecheck --local --no-importers` for the fixture child and declaration was launched as run `20261220T134822192Z-23567-114bb1`, and captured snapshot `fb56edd87c51`; its compiler verdict is pending. No native playground build was started.
