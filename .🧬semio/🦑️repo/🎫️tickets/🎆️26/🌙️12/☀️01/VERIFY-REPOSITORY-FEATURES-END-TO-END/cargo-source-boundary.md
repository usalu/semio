# Cargo Source Boundary

The native XLSX retry at snapshot `a2ab0314390a` failed before Cargo: the source authorizer rejected the physical Vite resolution outside the sealed snapshot. The import chain reached Vite through the general build caller's graph orchestration, remote worker, landing gate, and Vitest runner.

The owned build invocation validator now lives in `🏗️build/📥️caller/🪪️owned/🟦️.ts`. Cargo and the shared command environment import that narrow module; the general caller re-exports the same validator. Its validation is unchanged. The authorizer's installed-package classification and closed-source checks are unchanged.

The actual Cargo source census on the live tree, using `censusNxAuthorizerSourcesV1` with `installed: true` and the selected Cargo kernel, completed with 1,809 source files and no Vitest runner. The neutral fixture's required and excluded paths passed on that census, both in the repository predicate and SQLite; adding the excluded path produced the expected rejection in both (`green: true sqlite=true`, `red: false sqlite=false`). TypeScript transpilation of the five changed source and test files passed. The command suite now checks that fixture against the captured Cargo closure and SQLite. The initial attempt to run that suite with `repo test-file --light` was refused because that command does not accept `--light`; it did not run tests. A fresh native retry is still needed to verify the sealed snapshot and the XLSX end-to-end operation.

## Managed XLSX retry passed command startup

The managed run on source snapshot `21ed4e546991` passed the previously failing sealed Cargo command startup, entered `cargo:build-entry`, and reached source admission around unit 390 of 713. The previous snapshot stopped at reference `add910d5` before Cargo. Neither XLSX suite has executed yet.
