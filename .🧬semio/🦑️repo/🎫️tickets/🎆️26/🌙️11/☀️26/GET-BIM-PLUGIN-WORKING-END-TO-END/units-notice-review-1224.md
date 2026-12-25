# Review: units + offset notice in `~/.frz/ccx` (2026-12-24)

Read only; nothing compiled or run. Paths are relative to `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/` unless they start with `✏️s`.

Verdict: the units half reads correct; the offset-notice half must be removed. It does not compile and ccx already does that job.

## Findings

### 1. Duplicate `fn georeference` (compile error E0428)
- `📥️import/🏗️ifc/🏛️spatial/🦀️.rs:172` (added by the patch) and `:266` (ccx's own).
- ccx's function already stores the map conversion and property sets as `Site::georeference`, and reports `site-offset-georeferenced`, `georeference-unnamed` and `site-offset-dropped`.
- Fix: delete lines 138-195 (`figure`, `length_symbol`, `file_unit`, the added `georeference`).

### 2. Unadapted `Vec<String>` code (E0308)
- `🏛️spatial/🦀️.rs:194` `i.notes.extend(found.iter().map(bilingual))`: `i.notes` is `Vec<Note>`.
- Fix: goes away with 1; also delete the import at `:5` (`notes::{bilingual, Note}`; `:283` uses the full path for `Note`).

### 3. Second `georeference(i)` call
- `🏛️spatial/🦀️.rs:305`. Once the duplicate is gone this runs ccx's function twice: `to_map` is applied again to the already mapped eastings, northings and height, `rotation += turn` and `true_north -= turn` are added twice, notes are doubled.
- Fix: delete line 305, keep `:303`. **This is the one real double transformation, and it would compile after fix 1.**

### 4. Obsolete tests, fixtures and note codes of the notice half
Their texts say "the model has no map position yet", which is false in ccx, and the codes would have no producer.
Fix, remove all of:
- `🏛️spatial/🧪️tests/🔬️unit/🦀️.rs`: the law `a_position_in_the_world_…` and the two added imports (`fixture_text`, `import_ifc2x3`/`import_ifc4`). The file is mounted by `✏️s/…/🧬️mutations/🔙️cascade-restore/📦️packages/🦀️rust/🪞️mirror/🦀️.rs:145`.
- `🏛️spatial/🧪️tests/🔮️oracle/🐍️.py` and `🏛️spatial/🧫️fixtures/🌍️georeference/🔣️.json`.
- `📤️export/🗒️notes/🦀️.rs:184-185` and the two entries in `📤️export/🗒️notes/🧫️fixtures/🔣️.json` (`:379`, `:383`).

### 5. Energy lock file not updated
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/Cargo.lock` has `semio-s-artifact-bim-model-ifc-2` but neither its new dependency `semio-s-artifact-stdio-ifc-geometry` nor that package (nor `-rings`). The energy workspace consumes the crate (`…/🔋️model/Cargo.toml:154`). The design note's "no `ifc-2` package there" was about another tree.
- A locked build of that workspace fails. Fix: update that lock with the repo tool (`dependencies_lock`). The model and hub locks list the edge already.

## Units: checks asked for

### Conversion exactly once: fine
- One-shot path: points stay instances and are scaled by the `_` arm; `geometry` is empty. Stream path: absorbed points and 3D lists are removed from the instances and scaled in `geometry`. Never both. Directions are in their own map.
- No other length-unit handling exists in the BIM importer or the energy IFC import; `map` is the only mapping and `to_si` runs once in it, before `Doc::new`.
- Map conversion: eastings/northings/height once (IFC4 attribute arm; 2x3 `rows` return early, so no second typed-measure pass); `Scale` is replaced, not multiplied. ccx's `reference_of`, `to_map` and `MAP_DISTANCE` now receive metres, as they expect.
- IFC 2x3 sets on project or site are both covered (matched by set name).
- Quantities, single values and enumerations: converted once and an own unit is unset, so `📐️quantities::Check` gets SI too.

### Not converted (none reached by today's importer, no fix needed for this patch)
- Untyped lengths of entities the importer does not read (ellipse, hollow profiles, `ElevationWithFlooring`, …).
- Derived measures (mass density, thermal) keep file units; `🧬️data/🦀️.rs` reads `MassDensity` as SI, which is right for files whose derived units are SI.
- `IfcPropertyBoundedValue`/`ListValue`/`TableValue` with an own unit would be scaled by the project factor (`📏️units/🦀️.rs`, `_` arm); the importer does not read them.

## Compile and test reading (units half): fine
- `Note` types at producers (`to_si`, `map`, stream `Mapping`, `finish`, `finish_step`) and consumers (`diagnostics_of`, tests via `bilingual`) match; units imports and test paths resolve.
- Dependency path resolves; `GeometryGraph` impl matches the trait; `Part21Value: GeometryValue` exists; `Decimal: From<f64>`.
- `map(Cow<…>)` callers are only `import_compacted` (borrowed) and the stream (owned). The `Cow` borrow ends before `Doc::new`; `to_mut` is after the read block. Held values are plain owned data or `&Part21Instance`, so the boxed future stays `Send`.
- Note: the units laws expect no notes for the four house cases; whether ccx's newer importer adds any can only be told by running them.

## Notes: fine
- All nine `ifc-*` codes have English and German rows (`📤️export/🗒️notes/🦀️.rs:224-232`) and fixture entries; every expected text in the units fixtures matches a row.
- `import.notes = assumed` (`📥️import/🏗️ifc/🦀️.rs:158`) is the only assignment to `notes`; everything later pushes or extends, so they survive, first in the list.

## Fixtures
- All `*.ifc` under `🧪️tests/🧫️fixtures` declare SI units for what they contain, so their expectations do not change. The inline foreign file without units (`📥️import/🏗️ifc/🧪️tests/🔬️unit/🦀️.rs:194`) now also gets `ifc-length-unit-assumed`; its test does not forbid that.
