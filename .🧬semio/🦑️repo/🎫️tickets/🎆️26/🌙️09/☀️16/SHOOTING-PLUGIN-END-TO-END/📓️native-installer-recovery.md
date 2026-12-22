# Native Installer Recovery

The prototype native build fixture names `.🧬semio/🦑️repo/⚡️cache/🗃️bin/prototype/repo/repo` as its executable. Publication resolves the actual artifact through `nativeRepoPublicationV1`, so the active build receipt remains authoritative for its precise location.

The supported single-flight installation entry is `repo run repo-mcp:install`. The installer rejects prototype artifacts and selects a release build. It checks the candidate's `--help`, dispatch challenge and native probe before publishing. The installer writes the active generation and user PATH during successful publication, so invoking it changes installation state.

A minimal no-build Cargo ingress smoke command is the candidate executable with `cargo -- --version`. This still exercises its Cargo ingress and capacity policy, and whether it is genuinely lightweight remains to be verified on the built candidate.
