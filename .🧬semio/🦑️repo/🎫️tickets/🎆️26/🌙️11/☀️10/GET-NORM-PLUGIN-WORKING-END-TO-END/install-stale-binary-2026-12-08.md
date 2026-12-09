# Stale prototype repo binary after `repo run repo-mcp:install` (2026-12-08)

## Decision point
- `repo-mcp:build` (cache:false, driver-owned freshness) runs `runBuildScript` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🟦️.ts`.
- It calls `shareBuiltArtifactsV1` (`📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🏗️built-artifacts/🟦️.ts`) with
  `sourceClosure = sourceClosureDigestV1(repoRoot, <repo-cli Cargo.toml>, "Cargo.lock")` and the toolchain identity.
- Local reuse: `builtArtifactsMismatchV1` compares `built-artifacts.json` (`sourceClosure`, `identity`, file sha256) with the request: log line "[setup] ... already present" / "[built] repo-prototype: already here for source closure 12e75408932d".
- Fleet reuse: the fleet setup task key is `builtArtifactsInputsV1` = {kind, name, sourceClosure, identity}. This is why the renamed binary was restored byte-identical (14:07).
- So the single freshness key is `sourceClosureDigestV1` in `🌎️hub/🏗️bootstrap/🧾️provenance/♻️phase-receipts/🔏️source-closure/🟦️.ts`. Nx and bazel inputs are irrelevant here.

## Root cause
The digest hashed only the directories of each crate manifest in the path-dependency closure.
`semio-framework-repo-cargo-generated-sources/📦️packages/🦀️rust/Cargo.toml` declares `[lib] path = "../../🦀️.rs"`, so its sources (`🦀️.rs`, `🧬️schema/generated.json` via `include_str!`) live above the package directory and were never hashed.
Edits at 14:01 therefore left digest 12e75408932d, the manifest matched, and the 13:42 binary was reused locally and from the fleet.
Second gap: any `include_str!`/`include_bytes!`/`include!`/`#[path]` target outside the crate's directories was also unhashed.
Aggravating: the install ran with "Tool code pinned for this run" (snapshot of tool code), so the 14:02 edit by another agent (the `[lib] path` directories) was not in effect at 14:05 anyway.

## Fix (`🔏️source-closure/🟦️.ts`)
- Kept the 14:02 change (directories of `path = "..."` source files named by manifests are walked).
- Added `RUST_FILE_REFERENCES`: after the walk, every hashed `.rs` file is scanned for `include_str!`, `include_bytes!`, `include!` and `#[path = ".."]` string literals; each existing target (relative to the naming file, anywhere in the repo, transitively for `.rs` targets) is hashed. Comments are included on purpose (over-inclusion is safe). A target outside the repo throws.
- Dangling symlinks and symlinked `node_modules` are skipped instead of throwing (covers the test added at 14:02).

## Language-agnostic vectors
- `🧪️tests/🐍️.py` oracle (independent, python) extended with the same rules; `🧫️fixtures/🔣️.json` regenerated with `--write`: the 7 existing digests are unchanged, 7 new cases: `gen`, `gen-lib-edit`, `gen-schema-edit`, `gen-included-bytes-edit`, `gen-mounted-edit`, `gen-nested-include-edit` (all must differ from `gen`) and `gen-unreferenced-edit` (must equal `gen`).
- `🧪️tests/🟦️.ts` already iterates every fixture row.

## Verification
- `python3 🐍️.py`: 14 cases ok.
- `repo capacity run --memory=2048 --cpu=2 -- repo test-file -- <tests/🟦️.ts>`: 2 pass, 0 fail.
- Live tree digest is now 1b9c1096b545 (or later) instead of 12e75408932d, so the next install rebuilds.

## Follow-up for the coordinator
Re-run `repo run repo-mcp:install` after this lands: the run must start from the new tool code (not a pinned older snapshot) so it computes the new closure, misses the old fleet record and rebuilds. `repo.stale-1342` was deleted.
