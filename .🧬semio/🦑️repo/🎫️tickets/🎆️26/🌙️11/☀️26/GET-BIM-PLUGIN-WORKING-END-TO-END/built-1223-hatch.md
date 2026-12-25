# Hatch pattern crate `semio-s-artifact-bim-model-hatch`

Folder `H` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🏁️hatch`

## Files (all new)

- `H/🦀️.rs`: definition types, `LIBRARY`, `find`, `HatchFill` (`new`, `step`, `progress`), segment cap, typed errors. No runtime dependencies.
- `H/🔣️.json`: JSON schema of the pattern library.
- `H/📚️library/🔣️.json`: diagonal, cross, brick, concrete, insulation-batt, earth, timber, steel, tile, solid; names in English and German.
- `H/📦️packages/🦀️rust/{Cargo.toml,🦀️.rs}`
- `H/🧪️tests/🧫️fixtures/🔣️.json`: 13 cases.
- `H/🧪️tests/🔬️unit/🦀️.rs`: library equals its JSON, fixtures in chunk sizes 1, 7 and unlimited, invalid input, paper scale.
- `H/🧪️tests/🐍️.py`: oracle (`python3 -I`; `--write` records expectations).

## Wiring needed (not done)

1. `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.toml` is listed in `live-overwritten-1223.md`, so it was not edited. Add to `[workspace] members`:
   `    "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🏁️hatch/📦️packages/🦀️rust",`
   Until then Cargo rejects the crate: it names that workspace but is not a member.
2. A consumer (plan and section linework, sheet and drawing exports): choose a pattern per material, pass `Placement { scale: pattern.scale.unit(denominator), .. }`, draw `solid` as a filled polygon.

## Verification

- Oracle: 13 cases, 0 failures, with the stdlib cut (Shapely and `jsonschema` are not installed; the Shapely branch never ran; the schema check is the script's own, covering only the keywords the schema uses).
- A throwaway Python transliteration of the Rust fill gave the same counts and lengths for all 13 cases. It is not a test of the Rust code.
- `rustfmt` ran on the new files.

## Untested

- Nothing was compiled; the Rust tests never ran. Cargo will also need to add the crate to the lock file.
- The patterns have not been looked at as drawings; spacings and shapes are a first choice.
- A line lying on a polygon edge, or a stroke ending in a corner, depends on a 1e-9 tie-break; fixtures with slanted strokes are offset to avoid slivers.
