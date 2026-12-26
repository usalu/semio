# 📥️ E1: IFC import keeps every element (plan-ifc-merge step 1)

Clone `~/.frz/ccy-pE`. **Not compiled, no Rust test run** (no cargo allowed). Python oracle run: `ok`.
`B` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/`, `IMP` = `B/🚪️io/📥️import/🏗️ifc/`.

## Behaviour
- Ids are planned before anything is read (`IMP🪪️identity/🦀️.rs`), one namespace for elements and types, so hosts, storeys, types, openings and groups resolve to the chosen id.
- Unique `Tag`/`ObjectType` is kept. Missing or shared → `ifc-{GlobalId}`; shared or empty `GlobalId` → suffix `-2`, … or `ifc-step{n}`. Positional ids (`w-{step}`, `st-{n}`, `site-{n}`, name-slug types and families) are gone.
- Openings take the filling window's or door's `GlobalId` (the export derives the product hash on the filling).
- Grid axis ids already taken or unlisted → `ifc-{grid GlobalId}-{n}`.
- **Deviation from the plan text:** in a shared tag, the instance whose `GlobalId` is the export's hash of that tag (our original; the others are copies) keeps it, so ids inside our authoring records (slab type, pad terrain, hosts) still point at it. In foreign files nothing matches and all sharers are renamed.
- Type objects of one authored family with identical records, and runs of one wall sweep (`SweepId`), stay one thing.
- Notice `ifc-ids-renamed` (EN/DE, count of elements and types) goes through the existing notes: import toast, import report, diagnostic `bim.ifc.import.renamed`.

## API (for steps 2–4)
- `ifc::Imported { model, notes, global_ids: local id → GlobalId }`; `into_parts()` gives `(model, notes)`.
- `map`, `import_document`, `import_compacted`, `IfcCursor::finish_step`/`finish` return `Imported`. `import_ifc2x3`/`import_ifc4` still return `(model, notes)`.
- `Import::identity(ifc)` replaces the removed `Doc::identity`.
- `global_ids` covers elements, types, openings, grid lines (the grid's), zones, area schemes, groups; no materials, no synthetic types or default site/building.

## Callers adjusted
`B/🚪️io/📄️natural-file`, `IMP🌊️stream` and its tests, units tests, reader test (identity assertions removed), foreign-file test (`w-…` → `ifc-w`).
Two test signatures already said `Vec<String>` where the importer returns `Vec<Note>` (stream, components): fixed.

## Tests
- Fixture `B/🧪️tests/🧫️fixtures/🏗️ifc/🪪️identity/` (`🪪️tags.ifc`, `🔣️.json`): duplicate/missing tags, duplicate/missing GlobalIds, original + copy, two same-tag types, duplicate storey names, opening, group.
- Rust law at the end of `IMP🧪️tests/🔬️unit/🦀️.rs` (ids, GlobalIds, references, renamed count 13, determinism).
- Oracle `B/🧪️tests/🪪️identity/🐍️.py`: ifcopenshell is **not installed** (venv and system), so it is an independent pure-Python STEP reader checking element counts and GlobalId lists.
- Notes catalogue fixture extended.

## Checks
`rustfmt --check`: the new module is clean; neighbouring import files were already unformatted and were not reformatted. No Cargo or lock edges changed; the import crate stays under the byte, file and line limits. `🧱️walls/🦀️.rs` imports `Doc` without using it (was so before).

## Closed afterwards
- Materials sharing a `Semio_Authoring` `Id`: the first keeps it, a differing one becomes `{Id}-2` (identical rows stay one material); name slugs never take a stated `Id`. Fixture: `m-steel` twice.
- Copied wall sweep (same `SweepId`): runs are one sweep only with equal settings and distinct `Run`, the authored `GlobalId` first; the copy becomes `ifc-{GlobalId}`. Fixture: `ws-1` with its two-run copy written first.

The notice now counts items of every kind; the fixture's renamed count is 15.

## Reading by a second reader (nothing compiled or run)

Fixed in `ccy-pE`: a renamed copy could still overwrite the original through keys taken from the authoring record. `🪑️components/🦀️.rs` inserted family solids under the recorded key and `🪟️curtain/🦀️.rs` did the same for curtain panel overrides, so the second wall or family took the first one's rows. A taken key now becomes `{key}-2`. These rows are not counted by the notice, and no fixture or test covers them.

Not changed:
- Annotations still use their recorded `Id`, so two `IfcAnnotation` with the same `Id` overwrite each other.
- A wall or other product aggregated into a non-spatial whole is not planned: it is named `ifc-{GlobalId}` without its tag and without being counted, and two such with one `GlobalId` overwrite each other.

## The open points, fixed (Python oracle `ok`; nothing compiled, no Rust test run)

- Annotations sharing an `Id`: the authored original, else the first, keeps it; the others become `ifc-{GlobalId}` and are counted.
- Products grouped under a parent that is not spatial and does not decompose into its parts (`IfcElementAssembly`) are now read, with their storey taken from that parent. Before, they were left out as standing on no storey, so the earlier note above was wrong on that. They keep their tag, and missing tags and shared `GlobalId`s are handled and counted like any other.
- Fixture: an assembly of three walls, a curtain wall and its copy with one override key, two family types with one solid key, a text note and its copy. Renamed count 21. Oracle and Rust law extended.

26.12.: the pure-Python STEP reader used as oracle for step 1 is our own, not an independent oracle; the `ifcopenshell` comparison is NOT RUN.
