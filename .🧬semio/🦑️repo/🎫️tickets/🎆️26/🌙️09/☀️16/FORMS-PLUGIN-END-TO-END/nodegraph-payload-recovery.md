# Distribution payload recovery

NodeGraph retry `20261227T040034303Z-9614-suvzhf` stopped during native-driver discovery on missing `🧑‍💻dev/🚚️distribution/🗜️payload/🟦️.ts`. Its live shard-worker importer references this exact path; it is not a stale launcher path. That importer matches signed g1-server SHA-256 `ab851c9bc04934ccc0ef532faea472ba4296803095bac53c1a84f5956ba6ef03` (`20261227T040447018Z-18363-e8gs0w`, `20261227T040447003Z-18365-ehzt7n`).

The exact server payload source SHA-256 `c457ba3fee83e42baf3c4561a8fce55ce2ea60462df6f89fbc2c577d9622af65` was restored create-only with path and digest checks (`20261227T040500085Z-18901-bjen0p`). Light verification exercised the actual WebAssembly compiler on raw and gzip core bytes, checked the memory-limit callback and 404 refusal (`20261227T040523439Z-19631-kprunz`). No native build was started by this audit.
