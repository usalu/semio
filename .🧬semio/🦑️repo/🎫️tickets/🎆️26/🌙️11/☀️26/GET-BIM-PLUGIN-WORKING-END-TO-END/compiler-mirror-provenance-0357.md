# Compiler mirror provenance

The f23 component publication refused snapshot provenance because 7,576 compiler input paths named its generated closed Cargo workspace mirror. The receipt owner now projects an input to its authored path only after checking the exact mirror marker and root, the actual mirror directory, the top-level symbolic link, and physical equality with the authored leaf. The original physical evidence is unchanged.

The preexisting neutral fixture and SQLite oracle failed before the change (run `20261221T035614091Z-35956-b6g580`) and passed after it (`20261221T035640911Z-37106-5ckzds`). A read-only replay of all 7,576 f23 mirror inputs against the sealed snapshot found zero mismatches (`20261221T035700989Z-37918-po1svc`).

The broader receipt suite had 27 passes and one separate binary dep-info discovery failure (`20261221T035712278Z-38294-g0vsy7`); that case does not call the changed projection.

The failing assertion expects a Cargo uplift and a checksum-verified compiler record to remain together in `unit.depInfo`. The actual owner in `native-build/🟦️.ts:1117` applies `cargoCompilerDepInfoV1` before storing discovery evidence, preserving only the verified compiler record when it identifies the target; the following lines build source witnesses from that selection. The fixture's later assertion independently expects the same compiler-only selection. This is a stale intermediate-result assertion, not a tool-environment failure; the later negative vectors were not reached in this run.

After correcting only that assertion, the full receipt test file and mirror test passed together: 29 tests, 372 assertions, including all binary discovery negative vectors (`20261221T035920413Z-43255-d97lgg`). No production behavior was changed for the stale assertion.
