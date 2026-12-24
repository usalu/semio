# 🔎️ Runtime audit: how the typed conversion graph is registered, executed and tested

Read-only. Nothing was built or run, except `repo --help`, `repo test-rust --help` and one `repo test-file --dry-run`. "Verified" means read in source; "inferred" is marked.

Path abbreviations:

- `OS` = `🧰️framework/🛍️products/💻️os`
- `MECH` = `OS/🔨️modules/🚪️io/🧭️io-mechanism/🦀️.rs`
- `ROUTER` = `OS/🔨️modules/🔌️plugin/🖥️host/🧭️routers/🚪️io-router/🦀️.rs`
- `DRAW` = `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing`
- `P2D` = `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d`
- `SUB` = `🏅️standards/🔖️1/🪆️subsets/✳️any`

## 0. Headline findings

1. The `IoEntry` graph runs only inside one process: the guest that registered the edges, or a native binary linking several artifacts.
2. No cross-plugin `IoEntry` route works in production. The node host registers every plugin with an empty `io_entries` slice (`OS/🔨️modules/🏃️run/🧠️wasmtime-node-host/🦀️.rs:471`).
3. The stdio semio hub is not in the `IoEntry` graph. `s.stdio.semio` edges are `ComposerEntry` rows (e.g. `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔢️value/🚪️io/📤️export/🦀️.rs:53-70`).
4. Neither UI nor MCP import/export consults `io_route` for plugin artifacts.

## 1. Recipe: add one edge (verified)

An edge is one directed hop with one side native: serializer = native -> foreign (export), deserializer = foreign -> native (import).

1. Implement the trait (`MECH:28-56`).
   - `Serializer<Snapshot>`: `const INTO: Dialect`, `const FIDELITY: IoFidelity`, `async fn serialize(&S, &ArchiveChildren, &mut IoRunControl) -> IoResult<IoPayload>`; optional `OWNED_FACTORY`.
   - `Deserializer<Snapshot>`: `const FROM`, `const FIDELITY`, optional `CONFORMANCE` and `sniff`, `async fn deserialize(&IoPayload, &mut IoRunControl) -> IoResult<S>`.
   - Call `control.checkpoint()` (see `P2D/SUB/🚪️io/📇️routes/🦀️.rs:28`). The thunk uses `resolve_ready`, so the future must complete without suspending (`MECH:970`, `:1007`).
2. Build the row with a constructor, never an `IoEntry` literal: `serializer_entry::<S,T>(NATIVE)` / `deserializer_entry::<S,T>(NATIVE)` for pack-native snapshots (`MECH:964`, `:1004`), `*_entry_text` for DSL-text-native (`MECH:976`, `:1017`). `S` needs `ArtifactPack` (or `ArtifactDsl`) plus `ArtifactNativeSnapshot`. A deserializer row always has `sniff: Some`, so descriptors say `sniffs: true`.
3. Add the row to the subset's `&'static [IoEntry]`.
   - Drawing: the `OnceLock<Vec<IoEntry>>` in `DRAW/🦀️.rs:110-128`, returned as `IoDeclaration { native, entries: entries() }` (`:130-138`).
   - Puzzle 2d: `rows()`/`entries()` in `P2D/SUB/🚪️io/📇️routes/🦀️.rs:72-90`, passed by `P2D/🏅️standards/🔖️1/🦀️.rs:100-110` (`artifact_with(routes)`); a composition root may append rows (the pdf export crate).
4. Registration is automatic: `IoDeclaration.entries` (`OS/🔨️modules/🔌️plugin/📜️declaration/🌳️tree/🦀️.rs:88-91`) is collected by `commit_artifact_declarations` and handed to `io_register` (`OS/🔨️modules/🔌️plugin/🧩️extension/🛬️lifted/🌳️tree/🦀️.rs`, `io_batches` loop near `:118-121`), reached by `PluginBuilder::declare_artifact(..).try_build()`.
   - `io_register` is atomic; a different entry for an existing `(from,into)` is refused (`MECH:423-435`). `preflight_io_entries` also rejects differing fidelity (`declaration/🌳️tree/🦀️.rs:317-345`).
   - The `SQLITE_SNAPSHOT` dialect may not be hand-registered (`MECH` `build_proposed`); they are synthesized from the native snapshot codec.
   - Register only edges whose native side the plugin owns: `describe` drops others (`OS/🔨️modules/🔌️plugin/🛂️describe/🦀️.rs:147-158`).
5. Cargo: the crate that declares the routes depends on the foreign format crates it names. Drawing puts them in the io sub-crates (`DRAW/SUB/🚪️io/📦️packages/🦀️rust/Cargo.toml:41-54`, e.g. `semio-s-artifact-stdio-svg = { workspace = true }`), and the artifact crate depends on `-read`/`-write` (`DRAW/📦️packages/🦀️rust/Cargo.toml`). Puzzle 2d declares the foreign `Dialect` constant locally, so no crate is needed for the coordinate itself.
6. TypeScript mirror: `SUB/🚪️io/🟦️.ts` exports `ioEntries: IoEntryDescriptor[]` `{from, into, fidelity, sniffs}`, same order as Rust (`DRAW/SUB/🚪️io/🟦️.ts`). 13 artifacts have one; puzzle 2d has none.
7. Parity fixture: `SUB/🚪️io/🧪️tests/🧫️fixtures/📇️descriptor-parity.json` (`entries`, `unsupportedPairs`, `invalidEntries`, `mismatches`). Checked by Rust `DRAW/🦀️.rs:153-171` (ordered equality with `io().entries`) and TS with Ajv as third-party oracle `SUB/🚪️io/🧪️tests/🔬️descriptor-parity/🟦️.ts` (run by the `io-descriptors` segment, `✏️s/🔌️plugins/🖍️draw/📦️packages/🟦️typescript/📜️script.ts:82`, project `@semio-tech/draw-js`).
8. Committed package descriptor: `🌎️hub/🧩️compositions/<plugin>/🧩️component/🔣️.json` (and `🛂️.descriptor.semio`) lists `contributions.ioEntries` `{owner, counterpart, direction}`. Regenerate with `repo components describe …` (inferred from `repo --help`; not run).
9. Behavioural test with a third-party reader of the output. Puzzle 2d's pattern: `🌎️hub/🧩️compositions/🧩️puzzle/🧪️tests/🔬️surface/🦀️.rs:~130-175` with `🧫️fixtures/🚪️io-routes/🔣️.json` (exports, imports, payload kinds, round-trip mirror). An added route must be added to that fixture.
10. Optional retained (chunked, cancellable) export: `OWNED_FACTORY` (puzzle 2d `JSON_FACTORY`); drawing also has `📤️export/📦️owned/🧪️tests/serializer-ids.json`.

## 2. Cross-plugin execution

### What runs where (verified)

| Path | Who runs a hop | Graph | State |
|---|---|---|---|
| `io_route` + `io_run*` (`MECH:519`, `:847`) | the calling process, in-memory `fn` pointers | process-local registry | works |
| Guest job `semio.io-run` (`OS/🔨️modules/🔌️plugin/⚛️reactor/💼️jobs/🦀️.rs:700-727`) | the owning guest, exactly one hop | that guest's registry | implemented |
| `IoRouter::run_io` (`ROUTER:364-396`) | host loops hops, one `semio.io-run` job per owner guest | merged plugin rosters | no production caller, empty graph |
| Guest effect `io-run` | nobody | none | refused |

- `io_run` refusals: `…/🖥️host/📥️imports/🦀️.rs:928-929` (`not_wired`), `:456` (effect has no kernel `Effect` variant, law at `…/🖥️host/🧪️tests/🔬️wasmtime-runtime/🦀️.rs:48`), `…/🎭️guest-runtime/🏠️wasmtime-host-state-and-wit-hosts/🦀️.rs:290` (poll-backed fault), `…/🖨️describe/🛂️descriptor-emission/🦀️.rs:211`. `registry_query` (carrier of `io-routes`) is `not_wired` too (`📥️imports/🦀️.rs:924`).
- `RouterEffect` has `IoCompose` but no `IoRun` (`…/🖥️host/⚡️effects/🌉️router-effect-handler-and-jobs/🦀️.rs:12-22`).
- `PackageDescriptor.contributions.io_entries` is `{owner, counterpart, direction}` with no fidelity or sniffs, while `IoRouter::register_plugin` wants `io_schema::IoEntryDescriptor {from,into,fidelity,sniffs}`. So the empty slice at node-host `:471` cannot simply be filled from the descriptor (inferred consequence).

### Does A -> stdio semio hub -> B work today? No.

1. Hub edges are composer rows, absent from the `IoEntry` graph.
2. The host `IoEntry` graph is empty (node-host `:471`).
3. A guest cannot ask: `io-run` and `io-routes` are unimplemented.
4. Even once wired, `run_io` refuses the whole route if any hop is owned by the calling plugin (`ROUTER:372-378`). A route starting in A therefore cannot be initiated by A; it must be host-initiated, or the guest must run its own hops locally.
5. The older cross-plugin `compose` is one hop and dispatches job `semio.compose` (`ROUTER:295-317`), which is not among `BUILTIN_JOB_KINDS` (`jobs/🦀️.rs:45`); I found no guest registration, so it would fault `job.unknown-kind` (inferred).

Inside one native process that links A, the hub and B, a route A -> X -> B works if both hops are `IoEntry` rows: the deserializer emits the native binary pack and serializers take binary (`MECH:965`, `:1014`).

### Limits, ties, control (verified)

- `max_hops` is clamped to 3 (`MECH:491`, `ROUTER:129`); 0 is an error. Callers: host `io_routes`/`run_io` pass 3 (`ROUTER:347`, `:370`); workflow media export/import pass 3 (`OS/🖥️host/🔀️workflow/🦀️.rs:634`, `:753`); SQLite snapshot ops pass 1 (`…/⚛️reactor/🏃️runtime/🧰️ops/📄️document/🦀️.rs:128`, `:145`); TS `IoEntryGraph.route` defaults to 3.
- Ranking: highest minimum fidelity, then fewest hops, then the lexicographically smallest comma-joined `into` coordinates (`MECH:457-515`, `ROUTER:68-84`, TS `🧰️framework/🔨️modules/🎠️kernel/🚪️io-router/🟦️.ts:~125-160`). TS uses `localeCompare`, Rust byte order: a possible parity gap (inferred).
- A native <-> `SQLITE_SNAPSHOT` hop short-circuits and cannot be an intermediate (`MECH:520-525`, `:855-858`).
- Cycle-free DFS over simple paths, scanning the whole map at every node and materializing every candidate (`MECH` `walk_routes`). `io_route` also clones the registry per call (`MECH:526`). Cost will matter for an all-pairs mesh (inferred).
- Cancellation: `IoRunControl::checkpoint()` before and after each hop (`MECH` `resolve_run`), plus whatever the hop calls. No per-hop progress event and no partial result; host `run_io` has drivers per job but reports no route-level progress. An error in hop n discards earlier output.
- Host conflicts: one owner per `(from,into)` (`ROUTER` `io_entries_conflict`).

## 3. What UI and MCP use, and where a finished graph would surface

| Surface | Mechanism | Evidence |
|---|---|---|
| UI natural file open/save | editor declares `formatKind` actions; host calls the app's media export/import | `OS/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts:85-115`; `…/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx:395-452`, `:596-640` |
| UI editor commands | per-editor commands, e.g. drawing `exportDocument`, `importSvg`, calling serializers directly | `DRAW/SUB/✏️editor/🚪️io-commands/🦀️.rs:13-31` |
| MCP `artifact.export` | media output port: `AppCommand::ExportMedia` to the owning plugin | `OS/🔨️modules/🌉️mcp/🗿️artifact/🦀️.rs:~400-440`; `…/🛂️gateway-backend/🧩️artifact-creation-and-routing/🦀️.rs:117-133` |
| MCP catalog | one `<plugin>.io.<owner>:<dir>:<counterpart>` Job capability per descriptor row, generic schema; I found no executor for it (inferred) | `…/🗂️catalog/📚️catalog-compile/🦀️.rs:154-159`, `…/🏭️capability-builders/🦀️.rs:128-160` |
| MCP import | no `artifact.import` tool found | grep |
| Workflow media export/import | `io_route(native <-> carrier, 3)` + `io_run_with_snapshot_control`, falling back to composers then string handlers | `OS/🖥️host/🔀️workflow/🦀️.rs:625-700`, `:715-790` |

The workflow path needs an edge to `framework.io.binary`/`text`. Among stdio artifacts no `serializer_entry` call exists (only IFC hand-registers exchange rows, `…/🏗️ifc/🧩️composition/🦀️.rs:26`), so `native -> stdio.svg -> carrier` has no second hop. Only routes that alias a format dialect to a carrier constant reach it (inferred).

Missing to make the graph visible:

1. A host-side graph fed with fidelity and sniffs (descriptor schema change plus node-host and browser registration).
2. `RouterEffect::IoRun` / kernel `Effect::IoRun`, `io-routes`/`io-identify` query handling, and a host-initiated entry point; the TS `IoEntryGraph`/`ioRun` has no non-test importer found.
3. Carrier edges for every stdio format (or a rule that a stdio format's payload is its carrier).
4. A generic "Import…" / "Export as…" (UI and MCP `artifact.import`/`artifact.export format=`) listing reachable dialects from the graph with fidelity, plus progress and cancel.
5. Localized (en, de) labels per dialect.

## 4. Composer registry vs io-mechanism

- Separate statics and keys: composers are `IoKey{kind,standard,subset,direction,format…}` rows with `reads -> writes` (`OS/🔨️modules/🚪️io/📇️composer-entries/🦀️.rs:27`, `…/🏪️store/📦️codec/📥️lifted/🚪️io/🦀️.rs:67`); mechanism rows are `(from,into)` (`MECH` `EntryMap`). They share only the assembly publication lock (`MECH:413-425`).
- Neither reads the other at routing time. `describe` merges both into `ioEntries`, every composer read becoming an `Import` row (`…/🛂️describe/🦀️.rs:121-160`). The host router keeps two graphs (`ROUTER:17-25`); only the composer one is populated.
- The mechanism is intended to supersede composers (debt D2 comments, `🔀️workflow/🦀️.rs:~685`, "W6 deletes"), but it has not: 79 files under `✏️s` mention `register_composer_entries`, against 25 files calling `serializer_entry`/`deserializer_entry`. New edges should be `IoEntry`; the semio hub must be migrated for hub routing to exist.

## 5. Tests

| Need | Test | Command (not run here) |
|---|---|---|
| Cheapest routing laws (fixture dialects) | `OS/🔨️modules/🚪️io/🧪️tests/🔬️io-mechanism-laws/🦀️.rs` | `repo test-rust -- 'semio-os-kernel::io::io_mechanism::laws::route_is_deterministic'` |
| Host merged-graph ranking (synthetic) | `…/🖥️host/🧪️tests/🔬️unit/🦀️.rs:40-130` | `repo test-file '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧪️tests/🔬️unit/🦀️.rs'` (dry run: `-p semio-plugin-host --lib`) |
| Cheapest with several real artifacts' edges routed and run | puzzle 2d+pdf, 3d, 5d in `🌎️hub/🧩️compositions/🧩️puzzle/🧪️tests/🔬️surface/🦀️.rs` | `repo test-rust -- 'semio-hub-puzzle::surface_tests::declared_exact_io_routes_restore_the_registered_native_document'` |
| Many stdio artifacts, snapshot hops only | `🌎️hub/🧩️compositions/🗄️stdio/🧪️tests/🚢️shipped-fleet/🦀️.rs:~500-555` | test target `shipped_fleet` of `semio-hub-stdio` |

Note the puzzle test builds single-hop `IoRoute`s from `io_entries()`; it never calls `io_route`. The test path spellings for `test-rust` are inferred from module mounts.

### Where an all-pairs matrix belongs (proposal)

- Fixture (language-agnostic): a JSON roster of `{pluginId, entries[]}` (reuse each `descriptor-parity.json`, or the committed `🔣️.json` descriptors once they carry fidelity) plus an expected matrix `{from, into, hops[], fidelity}` or `unreachable`, under `🌎️hub/🧩️compositions/🧪️tests/`.
- TS runner: `IoEntryGraph.route` over the fixture, needing no Rust build. Third-party oracle: a graph library's path enumeration, as dev dependency.
- Rust runner: `resolve_io_route` (`ROUTER:126`) over the same fixture in `semio-plugin-host` tests; pure, no plugin crates needed.
- Execution matrix (running payloads) needs one native crate linking all artifacts and hub; none was found. Extending per-composition surface tests is the cheap first step; an aggregate crate is a heavy build.
