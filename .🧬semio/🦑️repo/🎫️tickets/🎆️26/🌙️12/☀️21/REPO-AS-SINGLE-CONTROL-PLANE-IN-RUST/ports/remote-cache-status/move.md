# Port: `remote-cache status` native, and no TypeScript path for `evidence list`

Apply from the repo root: `git apply -p1 <this folder>/changes.patch` (`base.sha256` names the files it was built on). Needs `ports/fleet-facts` in the tree. The patch also adds the workspace member and deletes `🌐️remote-cache/📊️status/🟦️.ts` (the Bun helper only the native command used).

## What it does
- New crate `🌐️remote-cache/🔌️client` (`semio-framework-repo-remote-cache-client`): `ask(root, environment, cancelled, request)` refreshes the fleet facts within 2 s, resolves endpoint, contract and credential, sends the request, and on no answer / 401 / 403 refreshes anyway and asks once more. It creates no identity. `text`, `both`, `definition_validator`, `is` live there.
- `status`: observation in Rust (three probes and `/status` in parallel), renderings per tool in `🔧️tools/{🧶️nx,🏗️bazel,🐙️semio}/🌐️remote-cache/🦀️.rs`, heartbeat once a second, exit 130 on cancel.
- New fault reason `no-identity` (refused, and this machine has neither token nor identity): EN and DE, names a build or `repo remote-cache rotate`. Only the native command reports it; TypeScript still creates the identity while it refreshes.
- `evidence list`: no fallback; errors are printed in both languages and exit 1. TypeScript `remoteCacheEvidenceV1` answers `show` only.
- The fleet reader's `cache_evidence` became `cache_get(ctx, url, timeout, maximum)`.

## Stays in TypeScript
`remoteCacheStatusV1` and `🌐️remote-cache/📊️status/📥️observation/🟦️.ts`: the TypeScript command and many tests still use them. They can go when the TypeScript `remote-cache` command goes.

## Checked here (no cargo)
- rustfmt parses every changed Rust file.
- Shared cases from the TypeScript side: resolution (6), renderings (4 contracts × 3 tools), evidence answers: pass.
- The changed TypeScript evidence test in `🧪️tests/🟦️.ts`: passes (run from a scratch copy).
- Not checked: compilation, the Rust tests, a status run against a server.

## To run after compiling
- `cargo test` for `-remote-cache-client`, `-remote-cache-status`, `-remote-cache-evidence`, fleet status reader.
- `repo remote-cache status [--text --language de]` against the installed TypeScript output: same except `probes[].milliseconds`.
