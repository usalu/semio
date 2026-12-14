# Launcher Dependency Custody Investigation

Run 20261212T090222868Z-67352-otwys0 failed with fault 401af158. The recorded stack identifies withRepositoryRustUnitCodeV1 calling captureNxAuthorizerSourcesV1 with its default installed=false. The transitive implementation closure reaches build/📸️snapshot/🧊️frozen/📋️used, which imports the Vitest module to access testFileVitestDeclarationsV1; that module contains dynamic import("vitest/config"). The resolver finds .cache/b/d/m/j/82816453106c24a5663a/node_modules/vitest/dist/config.js; strict Source admission sends it to nxAuthorizerWorkspaceCandidateV1, which refuses node_modules.

Installed capture uses installedMarkV1 and records package identity separately in an in-memory capturedInstalled map. The immutable snapshot and compiler currently do not serialize or authenticate that map: compileNxAuthorizerSnapshotV1 reconstructs import projections without it and externalizes only the fixed nxAuthorizerInstalledPackagesV1 and Nx module lists. Enabling installed=true at the Rust compiler call would therefore not prove or preserve exact dependency store custody; it would also not resolve the snapshot compiler's handling of vitest/config. A correct general solution needs an authenticated package projection tied to the held dependency generation, carried through snapshot serialization, compilation and execution, with negative tests for foreign stores and package identities. No source or generation authority was changed.

A separate narrow finding: frozen/used imports the re-export from test-file/🧪️vitest/🟦️.ts even though test-file/🧪️vitest/📍️declarations/🟦️.ts expressly exists for snapshots to depend on declarations alone. Importing that module directly would eliminate this incidental edge without granting package authority, but would not solve the requested general classification.

No test or heavy build was run.

## Resolution and verification

The frozen used-source roster now imports testFileVitestDeclarationsV1 directly from the declaration-only module. This is the same exported function; the strict Source capture and the dependency authority remain unchanged. The existing used-source suite passed all four cases, including Vitest config and transitive import selection, with a Python TOML oracle for the cargo cases. A separate lazy eagerClosureV1 scan from the exact Rust compiler policy entry visited 2,840 source files and reported no installed package imports. This static scan is not a full held-source capture or a native build retry.
