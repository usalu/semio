# Raster startup-declaration scan (2026-12-24)

Result: **no certain startup failure** in `/private/tmp/l2` or `/private/tmp/l3`. Nothing edited in either tree. No build, no test, no `repo`. l3 was read while another agent was porting into it, so later edits there are not covered.

## Scripts
- `startup-scan-fault-notices-2026-12-24.py <file>…`
- `startup-scan-manifest-2026-12-24.py <tree> <commands-out.txt>`
- `startup-scan-tools-2026-12-24.py <tree> <commands-out.txt>` (its regexes skip turbofish `register(X::<A>::new)`; `RasterImageTilesJobFactory` in l3 was compared by hand)

## Rules

| Rule (source) | How checked | l2 | l3 |
|---|---|---|---|
| Fault notices: ≥3 kebab segments, unique, no blank cell, same placeholders (`validate_fault_notices`) | script | 242 ok | 273 ok |
| Commands: unique, classified, no action/command clash (`try_build_definition`) | script | 101 ok | 106 ok |
| Keybinding, described and classified ids exist | script (`undo`/`redo` are framework commands) | ok | ok |
| Tools: unique, each in the mode roster | script | 23 ok | 24 ok |
| Panel tab, window, utility, interaction, layout refs; arg ids | read; arg duplicates by script in l3 | ok | ok |
| Proofs equal the migrated commands, no duplicate (`project_tool_cancellation`) | script | 105 ok | 110 ok |
| Factories: no duplicate tool, `TOOL_IDS` = publication contracts, proofs = factory tools (`ArtifactToolFactoryRegistry::register`) | script; image tiles by hand | ok | ok |
| `app_commands!` ids and wire words unique, equal to manifest and window actions | script | 105 ok | 110 ok |
| Artifact definition: capability ids unique, each composer declared, composition-route length prefixes | script and reading | 21 ids, 9 composers ok | unchanged |
| Proof controller and document schema | read | ok | ok |

## Not checkable by script
- App and artifact schema descriptors against their facets.
- DSL language specs against grammar and protocol files.
- Numeric limits of execution contracts and factory admission.
- `io_register` conflicts with entries of other plugins (only raster's were read).
- Viewer manifest and proofs were read, not scripted.
- Expanded macro output (`app_commands!`, `dyn_enum_close!`).

## Noted, not a startup failure
Duplicate key chords do not fail assembly (no scope code for them); l3 reassigned many tool keys and this scan did not check chord collisions.
