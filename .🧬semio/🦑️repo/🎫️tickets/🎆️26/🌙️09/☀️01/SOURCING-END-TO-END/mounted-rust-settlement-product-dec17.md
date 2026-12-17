# Missing mounted Rust settlement product route

The product route accepts a closed proof containing only the volume UUID and the exact retained-record and original-receipt SHA-256 values. It checks the original issued invocation/control and checkout, rejects noncanonical proof paths, reads the bounded proof and validates its closed schema before entering the repository lease scope. It delegates the canonical Rust path and unchanged evidence to the Native `settleMissingMountedRustV1` owner, then returns and prints the actual result only after that owner completes.

The schema and independent Ajv fixture were red before the reader existed (`20261217T093119873Z-10791-kvklls`). The final focused run passed two tests and 13 assertions (`20261217T093221846Z-11446-rcwq6b`), including rejection of invalid paths and proof before lease acquisition. The separate Native owner was still being implemented at this run; no real settlement or disk operation was invoked.
