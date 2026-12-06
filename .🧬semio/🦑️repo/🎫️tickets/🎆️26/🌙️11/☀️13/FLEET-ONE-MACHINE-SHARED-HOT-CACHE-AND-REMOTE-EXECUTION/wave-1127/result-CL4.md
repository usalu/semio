ready to land: CL4a, CL4b, CL4c queued (chain FX21,FX20b -> CL4a -> CL4b -> CL4c), precheck OK for all three.

# CL4 result

## Measurement (gate method: readRustSourceClosureV1 under cfg test; script T/🧰️scripts/CL4/measure.ts)
- before: cli lib test unit 251 files / ~4.6 MB / 19850 lines (ceiling 192 / 3 MiB / 18.5k)
- after: 184 files / 2375809 bytes / 18171 lines (lib alone 173 files / 17936 lines)
- margin vs original ceiling: 8 files, 329 lines; bytes well under 3 MiB.

## Change
- New companion test crate `semio-framework-repo-cli-tests` (`⌨️cli/🧪️tests/🧿️companion`), `#![cfg(test)]`, mounts the moved test modules via `#[path]` with test files unchanged, through `repo_cli::test_seam` (`#[doc(hidden)] pub mod seam` per production module, items made pub).
- Moved: script_runtime (adoption, download, fleet_archive), launcher_registry, version, entrypoint, help, tools (pin, exec), owned_child, run_and_projection, resident_status (identity, revision), file_claims, machine_state, run_record.
- Policy: companion row added (test, 1310720 / 80 / 2000); cli test row restored to 3145728 / 192 / 18500 (CL4c).
- Root Cargo.toml member + Cargo.lock block derived from live bytes.

## Parts
CL4a 16 files, CL4b 13, CL4c 19. Stages in /Users/ueli/semio-wave-sp/1205/CL4/.

## Proof
- cargo check --lib --tests --bins green in overlay; moved tests pass in the companion.
- 3 remaining failures are baseline/environment (not caused by this change).
- Precheck: CL4a/b/c OK. Note conflicts.py crashes (IndexError, `p.split("/")[-2]` on top-level paths such as Cargo.toml when a chain conflict is reported) because of other lanes' stages (MM1e8, HR2b2h, JH2b8 etc. report chain-conflict); not mine.

## Unproven
- land gates; windows transport; `adopt` without cfg(windows).
- live mcp `test-rust` fixture drift is not mine.
