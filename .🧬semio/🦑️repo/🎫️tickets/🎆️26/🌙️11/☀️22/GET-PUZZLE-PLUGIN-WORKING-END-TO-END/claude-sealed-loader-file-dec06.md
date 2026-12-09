# Sealed loader as a content-addressed file (2026-12-06)

Cause: the loader (35.8 KB) was deflated and inlined in a `--eval` bootstrap, so the command line grew with the loader and `capturedCommandLineFitsV1` (32767) refused it.

Fix: `capturedLoaderArgumentsV1(loader,args,directory?)` (closure/bun/launch/mjs) now writes the loader as a read-only file `<sha256>.loader.js` (atomic temp+rename, replaced when its bytes do not hash to its name) and returns `[file,...args]`. The command line is constant in the loader size. The sealed store passes its entry directory, where the loader file already lives (`entry.loader(digest)`); other callers use a private per-user temp directory.
The aux loader (closure/bun/ts) no longer reads `process.execArgv` eval text: it requires `process.argv[1]` to be an absolute `<sha256>.loader.js` whose bytes hash to its name ("Captured loader digest changed" otherwise), refuses eval/print flags, and takes operands from `process.argv.slice(2)`; its loader identity is the file name digest.
Sites switched: sealed trampoline, sealed execution (store directory); promotion, command execute, adopted launch, resident composition use the default directory (same API).

Tests: launch tests/ts rewritten: self-authentication by name, tamper refusal, deadline, plus "a loader beyond the command line bound still launches within it" (loader > 32767 bytes, argv fits, file runs).
Verified after `SEMIO_REPO_SEAL=promote` (blocked for minutes by a peer's duplicate `memorySafetyActiveV1` declaration, then clean): `repo capacity status` and `repo tools exec --light cargo -- --version` work.
Note: the warden `bun-eval` pattern no longer matches loader launches (they are plain `bun file.js`).

## Follow-up (warden, moot bound, test migration)
- Warden: `bun-eval` pattern (schema json) now also matches `bun <abs>/<sha256>.loader.js`; the kind name stays (about 400 fixture rows use it). Added match cases and the python oracle's runtime rule. Warden tests/ts 82 pass, match test 9 pass.
- Added `capturedLoaderPrefixV1`; about 20 test files that hand-built `--eval loader --` now use it. The Nx runtime entry command (bun) now carries `[loaderFile, digest]` (schema arguments 2..4 items; node keeps `--eval`, still bounded by entry `maximumLoaderBytes`, so that bound still exists and its tests stay).
- NOT done: deleting `closure/tests/loader-bound` (its closure `maximumLoaderBytes` was removed by a peer, so it fails); deleting was refused by the permission classifier, so remove it by hand.
- Last runs: pass launch, loader-identity, lazy-reader, warm, workspace, promotion, pinned-closure, resolution, dependencies, recapture, entry-schema, entry, bazel, warden. Still failing: trampoline(1), store(1), process-chain(6), cache-root-refusal, sites(1 installed-absolute-without-resolution), stream (private-workspace guard), artifact-plan, reader-lifetime, closure/command tests, farm captured(2), captured-worker(1), memory footprint, portable-cli, cpu profile, bootstrap cli: mostly "test reached the live repository store" or relative-source-path guards, not triaged individually; some may still hold stale eval assumptions.
