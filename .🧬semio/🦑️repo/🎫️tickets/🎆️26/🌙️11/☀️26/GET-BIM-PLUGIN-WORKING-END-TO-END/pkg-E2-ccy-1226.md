# 📇️ E2: IFC exchange digests and the exchange record (plan-ifc-merge step 2)

Clone `~/.frz/ccy-pE34`; originals of every edited file in `~/.frz/e2-base`. **Nothing compiled, no Rust, TS or SQLite test run** (writing and reading only). Python merge oracle run: `ok`.
`B` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/`, `IMP` = `B/🚪️io/📥️import/🏗️ifc/`. No edited file differed between `ccy-pE` and `ccy-pE-snap`.

## Behaviour
- **In the file:** every exported element has the set `Semio_Exchange` (`Format`=1, `Key`, `Id`, `Kind`, `Digests` = `field=hex;…`); `IfcProject` has `Semio_ExchangeIndex` (`Format`, `Language`, one row per key: `whole kind id`). Names are not translated. Type objects carry theirs in `HasPropertySets`. The importer never reads them as properties.
- **Base of a merge** (`IMP🔀️merge/📇️exchange`, `compare::Basis`): `File` (index present), else `Record` (model's `exchange_records`, intact element sets over it), else `Missing` (adds and differences only). `classify` returns `Classification { basis, changes }`; `basis_label` has EN and DE.
- **Digests describe only the base.** Theirs is still read from attributes and geometry. An element set is used only if its `Key` is the carrying object's `GlobalId` and it matches the index.
- **Record:** `ModelSnapshot.exchange_records` (key → `id`, `kind`, `digests`) and mutation `record-exchange { upsert, remove }`, at most 98304 bytes each, inverse one row. `record_mutations(model, theirs)` builds them for an accepted merge. Export writes no history.
- **Recorded `GlobalId`s win** over the hash in the IFC export and in BCF.
- **Stamping** (`Stamp`): the written file is read back with `IfcCursor` in 256 KiB steps, then the sets are added. Used by the editor's export command (job and mounted work) and by the natural-file save.

## Not done
- No accepted merge exists yet (steps 5/6), so nothing calls `record_mutations` outside tests; no UI shows `basis_label` (step 7).
- The `s.bim.model → s.stdio.ifc` serializer hop is inside the export crate and does **not** stamp.
- The plan's header digest is left out (the file carries its own base); unused `compare::base_digest` is removed.

## Tests (written, not run)
- `IMP🔀️merge/🧪️tests/🔬️unit`: export → another tool (rename, move, delete) → merge with the sets (`File`), without them and no record (`Missing`), without them with a record (`Record`); sets not imported as properties; unmodified stamped export changes nothing; recorded `GlobalId` is exported.
- Fixture `🧫️fixtures/🔁️other-tool`. In the Rust law the "other tool" is an editor inside the test.
- IfcOpenShell is not installed. `🧪️tests/🐍️.py` has an independent pure-Python STEP reader/editor that writes the set layout into the frame fixture itself, edits, strips and picks the base. It validates the layout rules and expected table, **not** the Rust writer's bytes.
- Mutation fixtures `📇️record-exchange/✅️records-a-wall`, `🚫️repeated-key` (hand-written, check against real diff output).

## Files
**New** (under `B`):
- `IMP🔀️merge/📇️exchange/🦀️.rs`, `IMP🔀️merge/🧫️fixtures/🔁️other-tool/🔣️.json`
- `🧬️schema/🧬️mutations/📇️record-exchange/`: `🦀️.rs`, `🦠️mutation/🦀️.rs`, `🔺️diff/🦀️.rs`, `↩️inverse/🦀️.rs`, `🔣️.json`, `🧬️schema/🔣️.json` (mounted in the `mut-any-226` crate, tag 26046)
- `🧪️tests/🧫️fixtures/🧬️mutations/📇️record-exchange/…` (10 JSON files)

**Changed:**
- Merge: `IMP🔀️merge/{🦀️.rs, ⚖️compare, 🧾️projection, 📦️packages Cargo.toml, 🧪️tests/🔬️unit, 🧪️tests/🐍️.py}`, `IMP🧬️data/🦀️.rs`
- Export: `📤️export/🏗️ifc/{🧰️writer, 🧾️context}`, `💬️bcf`, `📄️natural-file`, `🚪️io/📦️packages Cargo.toml`, `✏️editor/🎮️commands/📤️export-model/{🦀️.rs, tests, Cargo.toml}`
- Schema: `🧬️schema/{🔣️.json, 🔗️.graphql, 🛰️.proto, 🟦️.ts}`, the same four in `📸️snapshot` and `🔺️diff`, `📸️snapshot/{🦀️.rs, 🧱️entities}`, `🔺️diff/{🦀️.rs, hand-written patches}`
- Mutations: aggregate `🦀️.rs`, `🔣️.json`, `🔗️.graphql`, `🛰️.proto`, `🟦️.ts`, `🤝️components-and-coordination/🟦️.ts`, `🏷️set-element-keynote` package `🦀️.rs`, protocol and grammar, `🔮️oracles`, `🏙️mutate-model-1-any` (feature, Rust list), inferences `🎯️dirty`
- SQLite: `🚪️io/🪶️sqlite/📸️snapshot/{🦀️.rs, 📏️cells, 🟦️.ts, 🗄️.sql, 🗄️schema, tests, counts fixture}` (table 175, field 88, DDL hash updated)
- `model/Cargo.lock`
- `🧵️elements/🦀️.rs` is in `e2-base` but unchanged.

## For the second reader
1. Compile everything, especially the new leaf, `📇️exchange`, the export command borrows (`Sealing`) and the merge tests.
2. New edges: `ifc-merge → mut-any-226, semio-ui-locale`; `export-commands` and `io → ifc-merge`. Check component size and crate limits with the repo checks (`🔺️diff/🔣️.json` is near 256 KiB).
3. Every export now also imports its own file once (time and memory). The last step of `Stamp` (rows, digests, writing all sets) is one synchronous step without progress.
4. `🔮️oracles/🔣️.json` and the feature table rows were edited by script; they may be generator-owned.
5. A tool that removes **all** property sets also removes `Semio_Authoring`; fields only the authoring record carries then differ and are proposed as updates. Not covered by a test (step 3 behaviour).
6. Elements without a name get generated names in exports. The index states only the project's language; with none, a reader in another language sees name differences on unnamed elements (conflicts, no wrong delete).
7. `IMP🪪️identity` recognises "originals" among shared tags by hash only, not by recorded `GlobalId`.
8. The SQLite, mutation and TS conformance suites for the new collection; the counts fixture's `witnessSha256` assumes an unchanged witness (no record row).

## Second reading
Reading only; no Rust, TS or SQLite run. The Python merge oracle was run after the edits: `ok`.

**Fixed (in `~/.frz/ccy-pE34`)**
- Open risk 5: rows now carry `unrecorded` (no `Semio_Authoring` in the file). `projection::bare` reads our own export without any property set; `exchange::forget` gives our value to every field of an unrecorded element that reads as in `bare`, so it is never proposed. This covers user property sets when all are gone. When the file has no authoring record at all, rows whose `~` or material key only the record yields count as present (no delete) and their stand-ins are dropped (no duplicate add).
- The record was used as base even for a file sharing no key with it, so it could propose deleting everything recorded. It now needs at least one shared element `GlobalId`.
- Fixture `🔁️other-tool`: `bareRecord` and `bareMissing`, asserted in the Rust test and in the Python oracle (the oracle models one record-only field, `phase`).

**Read, no change:** digests are only base and theirs comes from attributes and geometry; the export command emits only the download and notices (no mutation, no undo entry); recorded `GlobalId`s are taken at most once; `record-exchange` has diff, inverse, EN/DE label and labels in its schema, and is mentioned in the aggregate, GraphQL, proto, TS and SQLite files (mirrors spot-checked by search, not field by field).

**Still open**
- Not compiled. The new Rust assertions may show geometry-derived fields I could not predict (the leaning column without its record).
- An element deleted here whose record the file also lost is a `deletedHereChangedThere` conflict (never a silent write).
- An element that never had a record and lost its only property sets in another tool is not proposed as a removal (safe direction).
- `compare_file` does one extra export and import when any row is unrecorded.

## Test status, stated plainly (26.12.)

- The "other tool" in the step 2 test is our own pure-Python STEP editor, written together with the feature. It is **not an independent oracle**.
- Every test that needs `ifcopenshell` (a declared and locked dependency, `pyproject.toml`, 0.8.4.post1, not installed on this machine) is **NOT RUN**. It was not downloaded.
- The Rust, TypeScript and SQLite tests of this change are **NOT RUN**.
