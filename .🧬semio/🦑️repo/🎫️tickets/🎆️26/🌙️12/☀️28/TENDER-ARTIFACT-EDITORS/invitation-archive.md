# Portable Tender project invitations

The project ZIP manifest carries `unpriced: true` when the source document is marked as an invitation. The reader restores that status through `publication`, which verifies that the tender is free of prices, taxes and commercial warnings. A direct invitation backup may consist of only the manifest and current document. Estimates, including zero-value estimates, omit the field and require an original or selected files.

A regular project's `currentSha256` hashes the bytes of `current.tendering`. An invitation uses the SHA-256 of a compact UTF-8 JSON array containing the invitation domain, manifest version and lowercase SHA-256 of those same bytes. An added or removed invitation marker causes an integrity failure if the stored digest is retained. The ZIP member inventory and original and selected file bindings follow their existing rules.

The archive tests use a shared JSON fixture, Ajv to validate the manifest, Node's SHA-256 implementation to calculate the expected fingerprints and fflate to independently read and write the ZIP. The focused package and Layout suites cover malformed markers, marker additions and removals, correctly bound invalid invitation documents, and round trips with original-only, selected-only, combined and file-free invitation archives.

All 34 focused tests passed. Strict TypeScript checking passed for the implementation and focused test.
