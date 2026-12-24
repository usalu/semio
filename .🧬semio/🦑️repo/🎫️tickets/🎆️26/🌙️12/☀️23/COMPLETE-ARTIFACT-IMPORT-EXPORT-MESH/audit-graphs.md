# Artifact import/export mesh audit (read-only)

Scope: `✏️s/🔌️plugins/` for dag, flow, reasoning (wires), trinity (jack, rewriting), vcs, mathematical (equation), imperative (procedure), architect (program), energy (model), norm (15 artifacts).

Base for relative paths below: `/Users/ueli/Documents/semio/✏️s/🔌️plugins/`. Registry: `/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🚪️io/🧭️io-mechanism/🦀️.rs`.

## 0. Two registration channels (how to read the tables)

| Channel | Declared by | Registered by | Visible to `io_route` / `io_run` / `io_entries()` | Fidelity |
|---|---|---|---|---|
| IO-MECH (`IoEntry`) | subset `io()` returning `IoDeclaration { entries }`, or `C::io_entries()` | `io_register` (from `commit_artifact_declarations`, `🔌️plugin/🧩️extension/🛬️lifted/🌳️tree/🦀️.rs:120`) | yes. `io_route` walks only `io_mechanism_registry` (`io-mechanism/🦀️.rs` `resolve_route`, `io_run` line ~836) | declared per entry |
| COMPOSER (`ComposerEntry`, legacy) | artifact `io_registry::entries()` wired via `.composers(...)` in the artifact `declaration()` | `register_composer_entries` (`📇️composer-entries/🦀️.rs:27`). Each row `{writes W, reads [R..]}` yields edges R -> W (import key and export key, `composer_entries_by_key`) | no. Used only by `io_dispatch` / `io_compose_via` (`🌉️compose-dispatch/🦀️.rs`). Not in `io_entries()` roster, so the io-router never sees these edges | none (ComposerEntry has no fidelity field). Leaf doc comments are quoted where present |

Consequence: a COMPOSER edge is real and dispatchable, but `io_route` cannot route through it. Multi-hop routes using hubs can only use IO-MECH edges.

Leaf `register()` observation: many converter leaves have `pub fn register() {}` (empty stub). Their edges, where they exist, are registered by the artifact's own `io_registry` closure, which calls the leaf's helper directly. So the empty `register()` does not by itself make a leaf dead. Leaves that are not referenced by any registry row are dead.

Hub check (global): no `io` leaf or `io()`/`io_registry` row in scope references a `s.stdio.semio@v1/*` dialect as `from` or `into`. Also no `s.stdio.*` source file references any scope artifact kind (grep of `🗄️stdio`). So there are zero hub edges, in both directions, for every scope artifact. Hub-related code exists only as helpers and schema children (listed in section 2).

## 1. Edge tables

### 1.1 dag

Dialect `s.dag.dag` (standard 1). Snapshot `DagSnapshot {schema, content: DagContentChild}`: directed graph of nodes and edges, held in a content child.

| Dir | Counterpart | Converter (under `🕸️dag/🗿️artifacts/🕸️dag/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/`) | Fidelity | Channel | Registered | Where |
|---|---|---|---|---|---|---|
| out | s.stdio.json (rfc8259) | `DagIntoJson`, `📤️export/🧵️serializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs` | Exact | IO-MECH | yes | `io/🦀️.rs:33` via `io::io()` (subset root `🦀️.rs:35`) |
| in | s.stdio.json | `JsonIntoDag`, `📥️import/...🔣️json/.../🦀️.rs` | Exact | IO-MECH | yes | `io/🦀️.rs:34` |
| out | s.stdio.txt (utf-8) | `DagIntoTxt`, `📤️export/...🔤️txt/.../🦀️.rs` | Exact | IO-MECH | yes | `io/🦀️.rs:35` |
| in | s.stdio.txt | `TxtIntoDag`, `📥️import/...🔤️txt/.../🦀️.rs` | Exact | IO-MECH | yes | `io/🦀️.rs:36` |

- Hub `s.stdio.semio@v1/graph`: in none, out none (registered).
- Unregistered helpers: `✏️editor/🎚️config/🚪️io/🦀️.rs` (lines 76-140): `dag_content_snapshot(DagScene) -> SemioGraphSnapshot` (132), `dag_scene_of_content(&SemioGraphSnapshot) -> DagScene` (137), `dag_graph_node`, `dag_node_of_graph`, `dag_graph_edge`, `dag_edge_of_graph`.
- Stubs: none found. Always-error leaves: none found.
- Missing: graph hub in/out (both directions).

### 1.2 flow

Dialect `s.flow.flow` (standard 1, subset `*` in io). Snapshot `FlowSnapshot {schema, content: FlowContentChild}`: widgets, synapses and layout in a content child. Declaration `🌊️flow/🗿️artifacts/🌊️flow/🦀️.rs:85` wires `.composers(io_registry::entries())`. No IO-MECH declaration.

| Dir | Counterpart | Converter (under `🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/`) | Fidelity | Channel | Registered | Where |
|---|---|---|---|---|---|---|
| in | s.stdio.json | `deserialize_text` in `📥️.../🔣️json/.../🦀️.rs` (leaf `register(){}` stub) | not declared | COMPOSER | yes | `io/🦀️.rs` `FlowComposerComposition` reads (`DEP_JSON`), registry row `composer_entry_of::<FlowAnyComposer>()` (line ~128) |
| in | s.stdio.txt | `deserialize_bytes` in `📥️.../🔤️txt/.../🦀️.rs` (stub `register()`) | not declared | COMPOSER | yes | same composer, `DEP_TXT` |
| out | s.stdio.json | `serialize_text` in `📤️.../🔣️json/.../🦀️.rs` (stub `register()`) | not declared | COMPOSER | yes | `io_registry` `ComposerEntry { writes: EXPORT_JSON, reads: [FLOW] }` (~line 129) |
| out | s.stdio.txt | `serialize_bytes` in `📤️.../🔤️txt/.../🦀️.rs` (doc: "verbatim", Exact) | Exact (doc) | none | **no** | leaf exists, no registry row |

- Hub `s.stdio.semio@v1/flow`: in none, out none (registered).
- Unregistered helpers: `🧬️schema/🦀️.rs:605` `flow_content_snapshot_from_working(...) -> SemioFlowSnapshot`; `:621` `flow_content_node_from_working`; `✏️editor/🖥️host/🦀️.rs:92` `flow_composed_content(&FlowSnapshot) -> Result<SemioFlowSnapshot, Fault>`.
- Stubs: `register(){}` in all four leaves (edges still exist via the composer row). Always-error: none.
- Missing: flow -> txt; flow <-> s.stdio.semio@v1/flow (both).

### 1.3 reasoning (`🔌️wires`)

Dialect `s.reasoning.wires` (standard 1, subset any). Snapshot `WiresSnapshot {wires_snapshot: DslValue, content: WiresContentChild, meta}`: wiring graph held in a content child.

| Dir | Counterpart | Converter (under `💡️reasoning/🗿️artifacts/🔌️wires/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/`) | Fidelity | Channel | Registered | Where |
|---|---|---|---|---|---|---|
| out | s.stdio.json | `WiresIntoJson` (`📤️.../🔣️json/...`) | Exact | IO-MECH | yes | `io/🦀️.rs:18` (`io()` at subset root `🦀️.rs:35`) |
| in | s.stdio.json | `JsonIntoWires` (`📥️.../🔣️json/...`) | Exact | IO-MECH | yes | `io/🦀️.rs:19` |
| out | s.stdio.txt | `WiresIntoTxt` (`📤️.../🔤️txt/...`) | Exact | IO-MECH | yes | `io/🦀️.rs:20` |
| in | s.stdio.txt | `TxtIntoWires` (`📥️.../🔤️txt/...`) | Exact | IO-MECH | yes | `io/🦀️.rs:21` |

- Hub `s.stdio.semio@v1/graph`: in none, out none.
- Unregistered helpers: `🧬️schema/🦀️.rs:329` `empty_wires_content() -> SemioGraphSnapshot`; `:437` `wires_content_snapshot(nodes, edges) -> SemioGraphSnapshot`; `:386` `wires_graph_node`, `:402` `wires_graph_edge`, `:351` `semio_value_from_dsl`.
- Stubs / always-error: none found.
- Missing: graph hub in/out (both directions).

### 1.4 trinity / jack (`🔌️jack`)

Dialect `s.trinity.jack` (standard 1). Snapshot `JackSnapshot {schema, name, manifest_id, camera, content child, ...}`: trinity node/edge graph with a composed content child.

IO-MECH entries come from `io_declaration::<C>()` (`🏅️.../🚪️io` and subset root `🦀️.rs:43`), which calls `C::io_entries()`. The live implementation is outside scope: `/Users/ueli/Documents/semio/✏️s/🧑‍💻dev/🔱️trinity/🪆️graph/🦀️.rs:74`, which returns `io::entries()` from `✏️s/🧑‍💻dev/🔱️trinity/🪆️graph/🚪️io/🦀️.rs:69-75`.

| Dir | Counterpart | Converter (dev tree `🪆️graph/🚪️io/`) | Fidelity | Channel | Registered | Where |
|---|---|---|---|---|---|---|
| out | s.stdio.json | `📤️export/🔣️json/🦀️.rs` (archive carrier: "retains the complete original native archive") | Exact | IO-MECH | yes | `entries()` row 1 |
| in | s.stdio.json | `📥️import/🔣️json/🦀️.rs` | Exact | IO-MECH | yes | row 2 |
| out | s.stdio.txt | `📤️export/🔤️txt/🦀️.rs` (same archive carrier) | Exact | IO-MECH | yes | row 3 |
| in | s.stdio.txt | `📥️import/🔤️txt/🦀️.rs` | Exact | IO-MECH | yes | row 4 |

- In-scope jack `🚪️io/` has only TS leaves for import/export; the Rust converters are in the dev tree (noted, outside scope).
- COMPOSER: `io_registry::entries()` (`🏅️.../🚪️io/🦀️.rs:14`) holds one self row `JackComposer` (reads = [JACK]). It is not wired into any `.composers(...)` call, so it is inert. No edges.
- Hub `s.stdio.semio@v1/graph`: in none, out none.
- Unregistered helpers: `🪆️content/🧿️semio/🧱️owned/🦀️.rs:57` `jack_content_snapshot_from_working(nodes, edges) -> SemioGraphSnapshot`, `:73` `jack_content_child_handle`.
- Stubs / always-error: none found.
- Caveat: the json/txt IO-MECH edges are archive carriers, so their Exact fidelity describes the carrier, not a semantic graph conversion.

### 1.5 trinity / rewriting (`♻️rewriting`)

Dialect `s.trinity.rewriting` (standard 1). Snapshot `RewritingSnapshot {working_graph: JackSnapshot, rule, parameter_bindings}`: a rule applied to a jack working graph.

| Dir | Counterpart | Converter (under `♻️rewriting/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/`) | Fidelity | Channel | Registered | Where |
|---|---|---|---|---|---|---|
| in | s.stdio.json | `📥️.../🔣️json/.../🦀️.rs` (`deserialize`, stub `register()`) | not declared | COMPOSER row exists, **not wired** | **no** | `io_registry` line 127-135; no `.composers` call in `♻️rewriting` |
| in | s.stdio.txt | `📥️.../🔤️txt/.../🦀️.rs` (stub) | not declared | COMPOSER row exists, **not wired** | **no** | same |
| out | s.stdio.json | `📤️.../🔣️json/.../🦀️.rs` (stub) | not declared | COMPOSER row exists, **not wired** | **no** | `EXPORT_JSON` row |
| out | s.stdio.txt | `📤️.../🔤️txt/.../🦀️.rs` (stub) | not declared | COMPOSER row exists, **not wired** | **no** | `EXPORT_TXT` row |

- IO-MECH: `io_declaration()` uses `entries: &[]`. Zero IO-MECH edges.
- Hub `s.stdio.semio@v1/graph`: none (rewriting has no hub converter; its working graph is a jack graph, not a hub snapshot).
- Stubs: `register(){}` in all four leaves. Always-error: none found.
- Missing: every edge in this table (the `io_registry` is dead code; the declaration never reaches `.composers`).

### 1.6 vcs (`🌿️vcs`)

Dialect `s.vcs.vcs` (standard 1, subset any). Snapshot `VcsSnapshot {schema, title, counter, notes, ...}`: a version-control record. History children were not inspected (unconfirmed).

| Dir | Counterpart | Converter (under `🌿️vcs/🗿️artifacts/🌿️vcs/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/`) | Fidelity | Channel | Registered | Where |
|---|---|---|---|---|---|---|
| out | s.stdio.json | `VcsIntoJson` (`📤️.../🔣️json/...`) | Exact | IO-MECH | yes | `io/🦀️.rs:29` (`io()` at subset root `🦀️.rs:29`) |
| in | s.stdio.json | `JsonIntoVcs` | Exact | IO-MECH | yes | `io/🦀️.rs:30` |
| out | s.stdio.csv (rfc4180) | `VcsIntoCsv` | Lossy | IO-MECH | yes | `io/🦀️.rs:31` |
| in | s.stdio.csv | `CsvIntoVcs` | Lossy | IO-MECH | yes | `io/🦀️.rs:32` |
| out | s.stdio.xlsx (ecma-376) | `VcsIntoXlsx` | Lossy | IO-MECH | yes | `io/🦀️.rs:33` |
| in | s.stdio.xlsx | `XlsxIntoVcs` | Lossy | IO-MECH | yes | `io/🦀️.rs:34` |
| out | s.stdio.zip (2.0) | `VcsIntoZip` | Exact | IO-MECH | yes | `io/🦀️.rs:35` |
| in | s.stdio.zip | `ZipIntoVcs` | Exact | IO-MECH | yes | `io/🦀️.rs:36` |
| out | s.stdio.txt (utf-8) | `VcsIntoTxt` | Exact | IO-MECH | yes | `io/🦀️.rs:37` |
| in | s.stdio.txt | `TxtIntoVcs` | Exact | IO-MECH | yes | `io/🦀️.rs:38` |

- Hub: in none, out none. No natural hub is declared for vcs (unconfirmed which hub it should use; a table or document hub is plausible for csv/xlsx).
- Stubs / always-error: none found.
- Missing: all hub edges.

### 1.7 mathematical (`➗️equation`)

Dialect `s.mathematical.equation` (standard 1, subset any). Snapshot `EquationSnapshot {graph: EquationGraph, geometry, notation child}`: expression graph with geometry and notation.

| Dir | Counterpart | Converter (under `➗️equation/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/`) | Fidelity | Channel | Registered | Where |
|---|---|---|---|---|---|---|
| out | s.stdio.csv | `EquationIntoCsv` | Lossy | IO-MECH | yes | `io/🦀️.rs:52` (`io()` at subset root `🦀️.rs:30`) |
| in | s.stdio.csv | `CsvIntoEquation` | Lossy | IO-MECH | yes | `io/🦀️.rs:53` |
| out | s.stdio.md (commonmark) | `EquationIntoMd` | Canonical | IO-MECH | yes | `io/🦀️.rs:54` |
| in | s.stdio.md | `MdIntoEquation` | Canonical | IO-MECH | yes | `io/🦀️.rs:55` |
| out | s.stdio.json | `EquationIntoJson` | Exact | IO-MECH | yes | `io/🦀️.rs:56` |
| in | s.stdio.json | `JsonIntoEquation` | Exact | IO-MECH | yes | `io/🦀️.rs:57` |
| out | s.stdio.txt | `EquationIntoTxt` | Exact | IO-MECH | yes | `io/🦀️.rs:58` |
| in | s.stdio.txt | `TxtIntoEquation` | Exact | IO-MECH | yes | `io/🦀️.rs:59` |

- Hub: in none, out none. Hub-shaped helpers exist but are unregistered: `🧬️schema/💡️inferences/🌿️cas-internals/🧮️expr/🦀️.rs:627` `equation_notation_from_graph -> SemioTextSnapshot`; `:633` `equation_results_from_graph -> SemioTableSnapshot`; `:642` `equation_computed_from_state -> SemioValueSnapshot`.
- Stubs / always-error: none found.
- Missing: text, table and value hub edges (both directions).

### 1.8 imperative (`📜️procedure`)

Dialect `s.imperative.procedure` (standard 1, subset `*`). Snapshot `ProcedureSnapshot {schema, flow: ProcedureFlowChild, text: ProcedureTextChild}`: procedure flow and text children. Declaration `📜️procedure/🏅️.../✏️editor/🦀️.rs:713` wires `.composers(io_registry::entries())`. No IO-MECH declaration found.

| Dir | Counterpart | Converter (under `📜️procedure/🏅️.../🚪️io/`) | Fidelity | Channel | Registered | Where |
|---|---|---|---|---|---|---|
| in | s.stdio.json | `📥️.../🔣️json/.../🦀️.rs` (`deserialize_bytes`, stub `register()`) | not declared | COMPOSER | yes | `io_registry` composer (`ProcedureComposerComposition` reads `DEP_JSON`, `io/🦀️.rs:61-100`) |
| in | s.stdio.txt | `📥️.../🔤️txt/.../🦀️.rs` (doc: Exact) | Exact (doc) | COMPOSER | yes | same composer, `DEP_TXT` |
| out | s.stdio.json | `📤️.../🔣️json/.../🦀️.rs` (`serialize`, stub) | not declared | COMPOSER | yes | `EXPORT_JSON` row (~line 160) |
| out | s.stdio.txt | `📤️.../🔤️txt/.../🦀️.rs` (`serialize_bytes`, doc: Exact, stub) | Exact (doc) | none | **no** | leaf exists, no registry row |

- Hub `s.stdio.semio@v1/flow` or `text`: none (registered). Unregistered helpers in `✏️editor/🎚️config/🚪️io/💾️binary/🦀️.rs`: `:110` `flow_content_snapshot_from_path(&Path) -> SemioFlowSnapshot`, `:159` `text_content_snapshot_from_seed(...) -> SemioTextSnapshot`.
- Stubs: `register(){}` in every leaf. Always-error: none found.
- Missing: procedure -> txt; all flow/text hub edges.

### 1.9 architect (`🏛️program`)

Dialect `s.architect.program` (standard 1, subset `*`). Snapshot `ProgramSnapshot {schema, meta, project, knowledge, benchmarks, register tables (stakeholders, users, activities, ...)}`. Declaration `🏛️program/🦀️.rs:90` wires `.composers(io_registry::entries())`. No IO-MECH declaration.

| Dir | Counterpart | Converter (under `🏛️program/🏅️.../🚪️io/`) | Fidelity | Channel | Registered | Where |
|---|---|---|---|---|---|---|
| in | s.stdio.csv (rfc4180) | `📥️.../📊️csv/.../🦀️.rs` (real: `import_registers_csv` Replace, register rows only; stub `register()`) | Lossy (doc) | COMPOSER | yes | composer `ProgramComposerComposition` reads `DEP_CSV` (`io/🦀️.rs:159-210`) |
| in | s.stdio.json | `📥️.../🔣️json/.../🦀️.rs` (`deserialize`, stub) | not declared | COMPOSER | yes | `DEP_JSON` |
| in | s.stdio.txt | `📥️.../🔤️txt/.../🦀️.rs` (`deserialize_bytes` as DSL, doc: Exact) | Exact (doc) | COMPOSER | yes | `DEP_TXT` |
| out | s.stdio.json | `📤️.../🔣️json/.../🦀️.rs` (stub) | not declared | COMPOSER | yes | `EXPORT_JSON` row (`io_registry` ~line 304) |
| out | s.stdio.zip (2.0) | `📤️.../🎒️zip/.../🦀️.rs` (stub) | not declared | COMPOSER | yes | `EXPORT_ZIP` row (~line 301) |
| out | s.stdio.csv | `📤️.../📊️csv/.../🦀️.rs` (doc: Lossy, `serialize_bytes`, stub) | Lossy (doc) | COMPOSER | yes | `EXPORT_CSV` row (~line 302) |
| out | s.stdio.xlsx (ecma-376) | `📤️.../📕️xlsx/.../🦀️.rs` (`serialize_bytes`, stub) | not declared | COMPOSER | yes | `EXPORT_XLSX` row (~line 303) |
| out | s.stdio.txt | `📤️.../🔤️txt/.../🦀️.rs` (doc: Exact, stub) | Exact (doc) | none | **no** | leaf exists, no registry row |
| out | s.stdio.tsv (iana) | `📤️.../📑️tsv/.../🦀️.rs` (`export_registers_tsv -> String`, not a Serializer) | n/a | none | **no** | helper only |

- Hub: `s.stdio.semio@v1/table` appears only as composed children (`ProgramBenchmarksChild`, schema lines 224-233, 280) and helpers `benchmark_table_from_records` (`🧬️schema/📸️snapshot/🦀️.rs:289`) and `benchmark_records_from_table` (:310). These are not io edges. Hub in none, out none.
- Stubs: `register(){}` in every leaf. Always-error: none found.
- Missing: program -> txt, program -> tsv; all table/document hub edges.

### 1.10 energy (`🔋️model`)

Dialect `s.energy.model` (standard 1, subset `*`). Snapshot `EnergyModelSnapshot {schema, model: EnergyModelState, referenced_model}`: an energy model state plus a link to a referenced model. Declaration `🔋️model/🦀️.rs:82` wires `.composers(crate::io::io_registry::entries())` (subset io `🚪️io/🦀️.rs:103-170`). No IO-MECH declaration.

| Dir | Counterpart | Converter (under `🔋️model/🏅️.../🚪️io/`) | Fidelity | Channel | Registered | Where |
|---|---|---|---|---|---|---|
| in | s.stdio.json | `📥️.../🔣️json/.../🦀️.rs` (`deserialize_bytes`, stub) | not declared | COMPOSER | yes | `EnergyModelComposer` reads `DEP_JSON` (`io/🦀️.rs:35-95`) |
| in | s.stdio.txt | `📥️.../🔤️txt/.../🦀️.rs` (DSL, falls back to IDF text; stub) | not declared | COMPOSER | yes | `DEP_TXT` |
| in | s.stdio.zip (2.0) | `📥️.../🎒️zip/.../🦀️.rs` (doc: Exact, stub) | Exact (doc) | COMPOSER | yes | `DEP_ZIP` |
| in | s.stdio.idf (25.2) | `📥️import/⚡️idf/🦀️.rs` (`deserialize_bytes`, real parser) | not declared | COMPOSER | yes | `DEP_IDF` |
| in | ⚡️epjson 25.2 | `📥️.../⚡️epjson/.../🦀️.rs` (781 lines, real decoder, stub) | n/a | none | **no** | reads list lacks it |
| out | s.stdio.idf (25.2) | `📤️export/⚡️idf/🦀️.rs` (`serialize`) | not declared | COMPOSER | yes | `EXPORT_IDF` row (~line 165) |
| out | s.stdio.zip | `📤️.../🎒️zip/.../🦀️.rs` (doc: Exact, stub) | Exact (doc) | COMPOSER | yes | `EXPORT_ZIP` row (~line 166) |
| out | s.stdio.json | `📤️.../🔣️json/.../🦀️.rs` (stub) | not declared | COMPOSER | yes | `EXPORT_JSON` row (~line 167) |
| out | s.stdio.txt | `📤️.../🔤️txt/.../🦀️.rs` (doc: Exact, stub) | Exact (doc) | none | **no** | leaf exists, no registry row |
| out | ⚡️epjson 25.2 (bridge, geometry, names, encoder: 58 + 152 + 111 + 657 lines) | `📤️.../⚡️epjson/.../🦀️.rs` | n/a | none | **no** | `epjson_from_model_json` (`🌉️bridge/🦀️.rs:41`) |

- Hub `s.stdio.semio@v1/table`: helper `energy_zones_table_from_model(EnergyModelView) -> SemioTableSnapshot` (`🧬️schema/📸️snapshot/🦀️.rs:36`), unregistered. Hub `model`: none. Hub edges in none, out none.
- Stubs: `register(){}` in JSON/TXT/ZIP leaves; epJSON leaves are real but unregistered. Always-error: none found.
- Missing: model -> txt; model <-> epJSON (both directions, the 25.2 epJSON leaves have real code); model <-> table/model hub.

### 1.11 norm (15 artifacts)

Shared pattern (confirmed for all 15):

- Dialect `s.norm.<x>`, `s.norm-eurocode.<x>`, `s.norm-eurocode-structural.<x>`, `s.norm-eurocode-materials.<x>` or `s.norm-energy.<x>` (standard 1). Snapshot `<Name>Snapshot`, a standard-model document (scalar fields and nested records).
- `🚪️io/🦀️.rs` has one `io_registry::entries()` holding only `composer_entry_of::<XAnyComposer>()`. Its reads = `[DIALECT]` (self), so the only edges are self-loops.
- The root `🦀️.rs` wires `.composers(io_registry::entries())`. No IO-MECH declaration.
- No `📥️import` or `📤️export` directories, no `serializer_entry`/`deserializer_entry`, no foreign dialect in any reads list.
- `import_stdio_kinds()` / `export_stdio_kinds()` return `&[]` (checked for 14 artifacts) or `&["<self>"]` (en1990).
- Header comment on each: "no stdio format bridges. W5a ... deleted the five degenerate leaves (csv/json/txt/xlsx/zip)".
- Hub edges in none, out none. Always-error: none. Empty stubs: none needed (no leaves).

Deviations:

| Artifact | Deviation |
|---|---|
| ⚖️en1990 (`s.norm-eurocode.en1990`) | `import_stdio_kinds` / `export_stdio_kinds` declare self. Native helpers `en1990_from_dsl_bytes`, `en1990_to_dsl_bytes`, `en1990_from_pack`, `en1990_to_pack` (`io/🦀️.rs:22-38`) are unregistered, native only, no hub. Module doc says "universal DSL/pack import+export" but nothing foreign is registered. Extra `🚪️io/🪞️records/🦀️.rs` (unconfirmed, not inspected). |
| 📇️iso16757, 🏭️vdi3805 | Have `🧬️twin-dialect` folders with no `.rs` files (twin-dialect edges unconfirmed). |
| 🖐️handcrafted-rows | Not an artifact: only `🦀️.rs` with UI row helpers. No subset, no io. |

## 2. Helpers that convert to or from a semio hub snapshot (all unregistered)

| Artifact | Helper | Direction | Hub | Location (base above) |
|---|---|---|---|---|
| dag | `dag_content_snapshot`, `dag_scene_of_content` | both | graph | `🕸️dag/.../✏️editor/🎚️config/🚪️io/🦀️.rs:132,137` |
| flow | `flow_content_snapshot_from_working`, `flow_composed_content` | to, from | flow | `🌊️flow/.../🧬️schema/🦀️.rs:605`, `✏️editor/🖥️host/🦀️.rs:92` |
| reasoning | `wires_content_snapshot`, `empty_wires_content` | to | graph | `💡️reasoning/.../🧬️schema/🦀️.rs:437,329` |
| trinity/jack | `jack_content_snapshot_from_working` | to | graph | `🔱️trinity/.../🪆️content/🧿️semio/🧱️owned/🦀️.rs:57` |
| mathematical | `equation_notation_from_graph`, `equation_results_from_graph`, `equation_computed_from_state` | to | text, table, value | `➗️mathematical/.../🧬️schema/💡️inferences/🌿️cas-internals/🧮️expr/🦀️.rs:627,633,642` |
| imperative | `flow_content_snapshot_from_path`, `text_content_snapshot_from_seed` | to | flow, text | `📜️imperative/.../✏️editor/🎚️config/🚪️io/💾️binary/🦀️.rs:110,159` |
| architect | `benchmark_table_from_records`, `benchmark_records_from_table` | both | table | `🏛️architect/.../🧬️schema/📸️snapshot/🦀️.rs:289,310` |
| energy | `energy_zones_table_from_model` | to | table | `🔋️energy/.../🧬️schema/📸️snapshot/🦀️.rs:36` |

## 3. Summary of missing edges (per artifact)

| Artifact | Hub in | Hub out | Registered foreign edges | Unregistered leaves with real code |
|---|---|---|---|---|
| dag (graph) | no | no | json, txt (both, IO-MECH) | none |
| flow (flow) | no | no | json, txt in; json out (COMPOSER) | flow -> txt |
| reasoning/wires (graph) | no | no | json, txt (both, IO-MECH) | none |
| jack (graph) | no | no | json, txt (both, IO-MECH, archive carriers) | none in scope (dev-tree leaves are registered) |
| rewriting (graph) | no | no | none (COMPOSER dead, never wired) | json, txt in/out |
| vcs (none declared) | no | no | json, csv, xlsx, zip, txt (both, IO-MECH) | none |
| equation (text/table/value) | no | no | csv, md, json, txt (both, IO-MECH) | none |
| procedure (flow/text) | no | no | json, txt in; json out (COMPOSER) | procedure -> txt |
| program (table/document) | no | no | csv, json, txt in; json, zip, csv, xlsx out (COMPOSER) | program -> txt, program -> tsv |
| model (model/table) | no | no | json, txt, zip, idf in; idf, zip, json out (COMPOSER) | model -> txt; epJSON in/out |
| norm x15 | no | no | none (self only) | en1990 DSL/pack helpers (native, unregistered) |

Unconfirmed: vcs history children and natural hub; fidelity of COMPOSER rows (not declared by the channel); `🪞️records` in en1990; the `🧬️twin-dialect` folders of norm artifacts; whether the procedure subset root declares an empty IO-MECH `io()` (no IoDeclaration found).
