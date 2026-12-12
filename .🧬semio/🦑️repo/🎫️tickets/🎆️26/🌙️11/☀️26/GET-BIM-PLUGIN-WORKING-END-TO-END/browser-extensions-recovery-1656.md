# Browser retained extensions recovery

Publisher run 20261210T164353049Z-8951-m5iipd was admitted, passed source and artifact checks, then exited 1 before authenticated readiness: `verifyServeInstanceV1` attempted to list a missing `5f47.../browser/prototype/runtime/react/bim/extensions` directory. No browser endpoint was accepted.

The instance seeder deliberately creates an empty private extensions directory when the source directory is absent. The generic verifier now admits that same case only if the physical source parent exists and the private inventory is empty. Present sources and private directories still pass the physical bounded inventory checks; nonempty inventories must match exactly by count and digest. Sourcing continues to require a nonempty source.

Registered captured test 20261210T165510024Z-18213-ds8470 passed 3 tests and 42 assertions, with 3631 used files unchanged against snapshot 8e71291feb0f. It covers the actual generic BIM verifier, unexpected private content, populated mismatch, strict Sourcing, source and destination symlinks, malformed source, missing destination and broken children; schema-first neutral vectors agree with SQLite. The browser guard binds this receipt and all 29 exact source/schema pins. A new launcher workspace-child proof and normal admission remain required before retry.
