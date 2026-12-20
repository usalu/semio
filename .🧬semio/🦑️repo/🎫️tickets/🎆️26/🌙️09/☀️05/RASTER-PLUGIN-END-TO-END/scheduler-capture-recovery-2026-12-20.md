# Scheduler Capture Recovery

Restored the missing scheduler capture module and its schema, tests and language-neutral fixture from g1-m02. The importing admission source, bounded-lines helper and scheduler receipt schema matched that peer byte-for-byte; restored content hashes were checked against peer sizes and SHA-256. A g1-m03 candidate depended on interfaces absent from the live tree, so it was not selected.

The focused Bun suite passed 5 tests and 24 checks, including the independent Python Cargo-message oracle, bounds and split UTF-8 (run `20261220T094741264Z-89969-g45zy3`). A static first-order check of 54 relative literal imports across admission, scheduler, proof, capture, tests and bounded-lines found none missing. It does not cover dynamic imports or establish full browser integration.
