# 🔀️ E34: merge projection (step 3), classifier (step 4), step 0 law

Clone `~/.frz/ccy-pE34`. **Not compiled, no Rust test run** (no cargo). Python oracle run: `ok`.
`IMP` = `…/🚪️io/📥️import/🏗️ifc/`, `OS` = `🧰️framework/🛍️products/💻️os/🔨️modules/`.

## New crate `semio-s-artifact-bim-model-ifc-merge` (`IMP🔀️merge/`)
- `⚖️compare`: std only. `Element`, `Side`, `classify(base, ours, theirs) -> Vec<Change>`, `align`, `digest`, `base_digest`. Implements the plan's table; a reused local id (kind changed) is a conflict.
- `🧾️projection`: `ours(schema, model)` = `P(model)`; `theirs(schema, document)`; `Projection::{align, renames, side}`. Rows are generic over the model's value (no per-kind code); properties and classifications are fields of their element; materials match by name; a `GlobalId` unknown to us becomes `ifc-{GlobalId}`.
- `👣️fingerprint`: canonical text of a placed product (class, name, world placement, representation, non-`Semio_` sets, type name, material), independent of STEP numbering.
- Edges: member added to the model `Cargo.toml`, package added to the model `Cargo.lock`. No hub edge. `ifc::Imported` gained `instances` (STEP id → imported id).

## Record versus geometry (risk 2)
Stale = an instance with an authoring set where `export(import(file))` does not state what the file states. It is read a second time without our sets, and so is our export of the record; fields differing between those two readings are geometry edits and replace the record's. If `export(result)` still differs from the file, the element is `outside` → conflict. Fixture `🧫️fixtures/👣️outside`: the leaning column of the frame export moved 1 m in x, record unchanged → `update position`.

## Tests
- `🧫️fixtures/⚖️compare/🔣️.json`: 16 cases of the table, shared by the Rust test and `🧪️tests/🐍️.py` (independent evaluation).
- `🧪️tests/🔬️unit`: the table; `P(P(x)) = P(x)` and "unmodified export changes nothing" (house, frame); the moved column.
- The oracle also checks in the STEP text that the moved point differs from the record. IfcOpenShell/`ifcdiff` are not installed, so no third-party IFC validation.

## Store findings
- **Risk 4: the preferred lane is not usable; fallback taken.** `HistoryLane` is persisted and skipped by undo, but the tag is local-envelope only, batch publication admits only `Document`, and `Emit` has no lane (file:line in the plan, "Where the record lives"). Record only on accepted merge; base digest in the IFC header. **Consequence to decide:** the first merge after an export has no stored base, so it cannot delete or auto-update. Per-element base digests inside the IFC file would fix that without history.
- **Risk 7:** a blob store exists (file:line in the plan, risk 7); step 8 stays, with blob references. Hub distribution of blobs not checked.
- **Step 0:** law `OS🏪️store/🧪️tests/🧪️large-gesture`, mounted in `🔄️sync/🧪️tests/🥧️bin-2`. Not run.

## Open
- Exchange record, header digest and export lookup are step 2; until then `ours` keys are our hashes and `align` has nothing recorded.
- Fields written by `update` still need the planner (step 5), including references on dependents and rejected adds.
- A renamed copy of an unnamed element can show as `outside` (its name equals the old tag): conservative.
- Reference renaming rewrites any non-free-text string equal to a file id.
- Stale files cost up to three exports and four imports; no progress or cancel inside `theirs` yet (step 6 needs it).

## Fresh read (1225, clone `ccy-pE34`; no cargo, not compiled)

Fixed:
- **Wrong delete:** a type, or a product without local placement, that the reader could not read was absent from theirs and not in `unread`, so it classified `delete`. `theirs` now also collects every stated key (`present`: all `GlobalId`s, `material:{name}`); a stated key without a row is `notRead`. Table case added.
- **Record trusted alone:** authored *type* objects were never checked (not placed, records in `HasPropertySets`), so an edit by another tool was silently `keep`. Containment and void host were not in the fingerprint, so a moved storey or host was silently lost too. Both are in `prints` now; `Semio_` sets are blanked inside type prints. A stale type can only end `outside` (conflict), not be taken.
- References to an element deleted here were renamed to `ifc-{GlobalId}` and looked changed by them; `renames` now also takes the recorded base ids.
- `align` could drop a row when two kinds shared a local id; it matches kind first and never replaces.
- IFC 4.3 was echoed through the IFC4 exporter; `📋️build-owners.json` lacked the new crate; `Canon::sets` iterated a borrow of `self` while calling `&mut self`.

Checked: Python oracle `ok`; `lock-strict-1224.py` 0 problems in all four locks; manifest and fixture paths, crate limits, callers; `rustfmt --check` parses the four Rust files. **Not checked:** compilation and type checking; the two projection laws (the wider fingerprint could make an unmodified export `outside` if export is unstable for types or containment); the step 0 law.

Left open: grids read without a stable per-axis id can classify as delete and add; without a base, two equal-field rows of different kinds would be `keep`.
