# Session Manifest Reconciliation

The formerly missing base was recovered and verified from g1-m06. The unapplied candidate retains the local `tool` classification and the peer workspace metadata, dependency set and more specific description. Python tomllib verifies that the candidate is exactly the peer TOML data with the local classification restored. Peer and local bytes remain preserved by content hash. Current peer head, independent parser tests, Cargo resolution and sealed verification are required before application.

Candidate: `929a0f581eef73f32fdc2845175fe6fe227c877228f84a977289cc043205452e`.

At 05:45 UTC the guarded candidate was applied after a current server read matched the held incoming hash, the local hash and held event matched their recorded values, and the unsealed daemon state was rechecked. The conflict was not resolved. The original live file failed the language-neutral vector; the preserved candidate and actual merged file passed against independent smol-toml and @iarna/toml parsers, one test with seven expectations. A read-only manifest check found the workspace version, edition and serde_json declarations and all path dependency manifests. Full Cargo resolution and sealed compilation remain unverified.
