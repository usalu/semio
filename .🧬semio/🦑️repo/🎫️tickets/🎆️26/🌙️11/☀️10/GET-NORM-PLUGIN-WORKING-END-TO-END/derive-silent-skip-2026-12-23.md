# The mutation derive silently skips what it cannot open

## Fault
`dsl/derive/mutations-expansion`, `require_retire_cold` (about lines 127 to 135): `read_dir` and `read_to_string` errors are answered with `continue`.
- A leaf that cannot be read cannot be checked, so the derive passes where it must refuse.
- The scanned sibling sources are not in the dep-info (no `include_str!` of them). In a shipped (offloaded) unit a missing one passes unnoticed.
- `compiler_resources::read` calls the compiler's path tracking for files it reads. `read_dir` must be checked for the same: without tracking, a new leaf does not retrigger the build. Not verified.
- The same pattern: `mutation_payload_law_test` reads the aggregate source with `unwrap_or_default`, which silently drops the demo cases.

## Proposal for the build pause
1. A language-neutral vector set: unreadable directory, unreadable file, non-UTF-8 file, added leaf with a hot value.
2. Both reads return a `syn::Error` naming the path (en and de from `retire-cold.json`). Absence is only accepted for a directory that does not exist.
3. `compiler_resources::read_dir` tracks the directory and every visited file, so dep-info, retrigger and offload inputs see the same set.
4. Test: the same vectors against the TS planner's recorded reads, so an offloaded unit ships every file the derive reads.

## Offload forecast (dropped)
About 1 min per norm on EN 1996 (36 declined compiles, 1581 unit-s, only 19 s of wall with nothing else compiling). Not worth it while the fault above exists.
