# Graph Closure Budget

Pinned Hub run `20261216T042237617Z-76742-3enp73` captured source `sha256:18877bd8203beac75aee6e000e314bc98ac11ecbd33d604074a009f8d6f7e4ff` and passed dependency preparation, then failed graph headroom with `Bounded closure proof I/O required` (reference `76e9697d`) after repeated orphan-retirement rechecks. It ended exit 1 before Nx started.

The closure proof now uses a dedicated operation-budget exhaustion error. Only retirement of an already complete proof turns that exact error into its completed byte and file counts; the proof is invalidated and no more leaves are touched with it. Initial incomplete capture, cancellation, physical mismatches and other errors remain refusals. Each performed retirement retains its reference, descriptor, hash and parent checks. The enclosing headroom routine remeasures and can proceed to other admitted recovery phases.

Managed `repo test-file` with source snapshot mode off, run `20261216T052035145Z-44330-meu6es`, passed three tests and 17 assertions: a schema-validated SQLite error decision table, a real 100-orphan image with a constrained proof budget confirming partial progress and invalidation, and a real headroom call confirming continuation to its alternate phase. The failed Hub cut predates the fix; it requires a fresh promoted implementation and held source for end-to-end verification.
