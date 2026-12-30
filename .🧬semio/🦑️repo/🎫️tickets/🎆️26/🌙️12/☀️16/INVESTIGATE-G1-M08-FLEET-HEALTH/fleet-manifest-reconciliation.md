# Fleet Manifest Reconciliation

The formerly missing base was recovered and verified from g1-m06. The unapplied candidate retains the local dependency removals and takes the peer description. The peer dependency data equals the base despite textual reordering; the local and peer Rust source hashes agree. Python tomllib verifies that the candidate is the local TOML data with the peer description added. Full Cargo resolution and sealed verification are required.

Candidate: `db272fd58d7c148c9c721d63e5b46fb1bb60db921de6e0e746d5ee9f53f138c7`.

At 05:51 UTC the guarded candidate was applied after the current server manifest matched the held incoming hash, the local event and preimage matched, both main and readiness Rust source files matched the server, and the unsealed daemon state was rechecked. The conflict was not resolved. The original file failed the language-neutral vector; the preserved candidate and actual merged file passed independent smol-toml and @iarna/toml parsing, one test with ten expectations. A read-only manifest check found the workspace version, edition and all named workspace and path dependencies. Full Cargo resolution and sealed compilation remain unverified.
