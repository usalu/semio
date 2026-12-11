# Replica Fallback and Frontier Audit

At 03:17:04 UTC the g1-m06 head advanced to segment 140 event 1779 byte 591151, HLC 1796959024505-000011-g1-m06, from event 1767 at 03:16:02. Its fresh attestation reported running code prefix a00bffd51cb7, 834925 files and 381380 incoming. Installed entry reports bootVersion 16. The heartbeat is not evidence that the large incoming backlog is settled.

Hub Cargo.toml remained SHA-256 e5f949c8e230c4e2dd3230ed9187f6a8cfe324d6e21722942473ac6bc5f67268 with 353 workspace members, 13 missing local Cargo.toml paths and no `semio-s-artifact-stdio-semio-kit-member` workspace alias.

Current live door SHA-256 `1aa7082921f1a21c2130c730eaaf240bf43813b90cc62829d1a8b1be4fe636f8` imports `🏛️sealed/🚦️trampoline/🛟️fallback/🟨️.mjs` at line 26; that file is absent locally. Latest physically listed store seal d170 was created 02:44:55 UTC; it and the next four seals list no such path and have no corresponding file. Bounded scans of the latest eight physical journal segments of g1-server, g1-m11 and g1-m06 found no event naming that path; this does not prove global nonexistence or predict later replay. Existing ticket `react-scheduling-verification-dec11.md` records that repo test-file and tools exec both failed on this missing path. No copying or source mutation occurred.
