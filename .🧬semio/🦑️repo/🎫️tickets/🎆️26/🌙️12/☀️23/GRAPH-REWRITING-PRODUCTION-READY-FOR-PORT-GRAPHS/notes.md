# 🗒️ Working notes

- Heavy builds go through `one-cargo.sh`, one at a time for all agents (16 GB machine).
- No git command that changes the repository or working tree. No worktrees.
- Engine interface: engine-interface.md
- Cargo form: `sh one-cargo.sh repo cargo --store=shared --configuration=prototype --parallelism=3 -- <args>`. Plain cargo needs `CARGO_BUILD_RUSTC=rustc` and an empty `CARGO_BUILD_RUSTC_WRAPPER`.
- Playground (unverified): `repo ./📜️script.ts dev playground trinity-rewriting react prototype`, port 6056. No trinity component and no descriptor emitter are published on this Mac, so the first run builds both.
- Node graph marks interface: graph-marks.md. Rule record: rule-record.md.
- Marks landed (graph-marks agent): `NodeGraphScene.marks`, `NodeGraphMark`, `NodeGraphMarkTone` (re-exported by `semio_plugin`, `semio_ui_declaration::ui`, `@semio-tech/framework`); empty in `base`. Gesture opt-in `capabilities_json` `{"editRows":{"insert":true,"insertWired":{..},"delete":true}}`: see marks/gestures.md.

## Rule schema (schema session)

- Records are written (compile check still pending): `✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🌳️typed/📜️rule/🦀️.rs`, path `…::schema::rule::{Rule, RuleNode, RuleEdge, RuleEndpoint, RulePort, RuleRole, RulePortDirection, RuleAssignment, ParameterSpec, ParameterKind, RuleStrategy, RuleMode, RuleDangling, RuleLimits}`.
- Mutations: `…::schema::mutations::RewriteRuleMutation`, leaf builders `create_rule_node` … `change_strategy`.

## Build queue (coordinator, 21:35)

- The machine lock appears to serve waiters in order. One slot per agent, several commands in one script.
- Fleet runs from this Mac are refused with `no-cut` until its replica has caught up. Retry later with `repo fleet run cargo check --on=<free worker>`.
- Order that unblocks most: engine, then schema crates, then Puzzle adapters and marks, then the editor.
- The `edit-lhs` narrows crate is deleted (3 lines removed from the editor `Cargo.toml`). Editor agent: the editor crate must now mount the surfaces that lived in operations, mut-any and narrows, in `✏️editor/📦️packages/🦀️rust/🦀️.rs`, and drop its `…_tests_narrows_lhs` / `…_operations::editor` re-exports:
  - `editor::rewriting::{delete_rule_clause, document}`, `commands::{node_graph_edit, set_lhs, set_rhs, set_parameter, add_rule_clause_command, reset_rule, set_active_example, patch_nodes, add_working_node_command, reorganize}`, `modes::edit::windows::jack` (files under `✏️editor/…`).
  - `viewer::rewriting` (component `👁️viewer/🦀️.rs`, `modes::view`, `modes::view::windows::rule`, their tests). The facades `R/🦀️.rs` and the v1 mirror already import `editor` and `viewer` from the editor crate.
  - Tests formerly mounted by narrows/operations: `👁️viewer/🧪️tests/🔬️unit`, `👁️viewer/…/📜️rule/🧪️tests/🔬️unit`, `✏️editor/🎮️commands/🧹️reorganize/🧪️tests/📐️document-mutation-reorganization`.
- Editor-facing renames: `Lhs`/`Rhs`/`Pattern` are gone; `lhs_graph_slots`/`rhs_graph_slots` -> `rule_graph_slots(&Rule)`; `rule_graph_position(snapshot, var)`; layout keys are node variables. `application::{compile_rule(&Rule), effective_bindings, parse_condition, parse_expression}` replace `apply_rule`/`build_rule_query`; the engine is re-exported as `semio_s_artifact_trinity_rewriting_inferences::engine`.
- Manifest id `rewrite-rule` (`graph_manifest::rewrite_rule`): node kinds `rule.{preserve,delete,create,forbid,match}`, edge kinds `edge.{preserve,delete,create,forbid,match}`.
- New examples: `examples::{prune_stubs, cap_open_ports, grow_chain}`; working graphs by child id in `content::EXAMPLE_GRAPHS`.
- Expression text: `compile_rule` and `rename-rule-variable` go through `…::schema::expression` (`R/🔨️modules/🔌️rule-text/🦀️.rs`), today an interim subset on the Jack parser (`=`, `!=`, `and`, `or`, literals, `$name`). It is to become calls of `semio-s-trinity-rewriting-expression::{parse, rename}` once the engine exports `Function` and that crate builds; its `rename` returns a `Result`, keep the text unchanged on `Err`.
- Rule expressions no longer use Jack: expression-language.md, crate semio-s-trinity-rewriting-expression.
- Settled semantics, highest precedence: semantics-decisions.md
- Second wave (record fields land now): second-wave.md
- Fleet runs: fleet-check.sh retries after each new cut (method from the GIS session). Its cut is valid for 30 s, workers need 6,144 MB free.
- Conformance suite final: 204 cases, 81 expression values. Decisions 1 to 18.

## Engine types landed (engine session, 21:48, not compiled yet)

- `Expression`: `Degree { var }`, `PortProperty { var, port, property }`, `In { value, options }`, `Call { function, arguments }`. `Function` has `Sin` and `Cos`, and no `Degree`. `MAXIMUM_DEPTH = 512`, `Expression::depth()`.
- `ForbiddenPattern { group, pattern, condition }`, `PatternPort.any` and `.free`, `Strategy.times`, `Match.ports` (build matches with `..Default::default()`), `Outcome::Completed`, `Domain { nodes, links, exclusive_ports }`, `NodeTemplate`, `PortLink`.
- `Rewrite::warnings()`, `MatchSearch::explanation()`, `MissReason::Inadmissible`.
- `Rewrite::with_domain` and `MatchSearch::with_domain` (builder, `new` keeps its signature), `any`, `free` and conflict overlap are declared or planned but not implemented yet.

## Expression crate (expression session)

- `semio-s-trinity-rewriting-expression` is a workspace member; `parse`, `print`, `rename`, `suggest`, `tokens` are written and NOT compiled yet (coordinator runs `expression/build.sh`).
- Editor agent: `suggest::Variable` gained `ports: Vec<Port { name, properties }>` for `var.port.property` completion. The struct literal in `✏️editor/🧮️expression-editor/🦀️.rs` (`fn scope`) needs `ports: …` (or `..Default::default()`). `TokenKind` and `SuggestionKind` have no new variants.

## Results (coordinator, 23:30)

- Green, TypeScript: node graph marks (scene plus 4 renderer files), rule vectors, sqlite contract and snapshot, binary64 transport, rule media, demo and demo session (7 rewriting files).
- Not run: 6 rewriting test files that only run through the package test target (window config ownership, document retirement, map ownership, document contract, two package command files).
- Not yet compiled in Rust: engine after the fix of its first two errors, expression language, rule schema crates, editor, Puzzle adapters.
- Dropped here because other machines had deleted them: `📋️project.json` of `component-codec` and `🎞️media` below `🔌️plugin`, with their rows in `📋️build-owners.json`.
- Order of the next Rust slots, one waiting job at a time: `core-tests.sh`, `schema/build.sh`, `editor/build.sh`, `puzzle/verify.sh`, `check-renderers` of the marks.

## Conformance suite connected (24 Dec, 00:50)

- `conformance/vectors.py <engine crate>/🧫️vectors/conformance.json` writes the 204 cases; the engine test `the_conformance_suite_holds_for_small_and_large_budgets` runs each with budget 1 and the largest budget.
- `values.json` and `syntax.json` are copied into the expression crate's `🧫️vectors`, so its tests no longer read this ticket folder. Copy them again after `author.py`.
- `Ending::of` lacked `Outcome::Completed`. Nothing of this has been compiled yet.

## First Rust results (24 Dec, 02:04)

- Engine and expression crates compile. Engine: 7 tests pass, 2 fail; expression: 10 pass, 2 fail.
- Conformance: 202 of 204 cases pass at both budgets. The other two expect one warning per assignment (decision 13); the engine session makes that change.
- The engine's 44 own failures: a partly written `strategy` or `limits` got zeros instead of the defaults. Fixed by the engine session with explicit field defaults.
- Expression fixes, not rerun: the vector `a.x = fl` wrongly expected `false`; `syntax.json` is deeper than serde_json allows and is now read with our own reader.
- Framework defect found: `#[value(default)]` on a struct fills a missing field with its type's zero value, not the value from the struct's own `Default` (serde takes the latter). A static scan lists 61 types with a hand-written `Default` that may be affected, among them our `RewritingWindowConfig`. Not fixed.
- Next slots: `schema/build.sh` (waiting), then the engine session's `engine/test.sh`, then `core-tests.sh` again.

## While the schema build runs (24 Dec, 03:35)

- Removed the exports `parse_condition` and `parse_expression` from the inferences crate: neither function exists and nothing uses them.
- Read `compile_rule` against the engine model: all fields match. `times` and the conditions of forbidden groups are still fixed to `None` (second wave).
- The editor agent is finished and must not be resumed (its context is very large). Fix editor build errors directly; its report is `editor/report.md`.

## Rule format build stopped on a framework crate (24 Dec, 03:41)

- `semio-os-infinite-board-dag-model` did not compile: `🔷️silhouette/🦀️.rs` had arrived, its mount in the crate root had not. Added the mount and its exports. Our own crates were not reached.
- New `check-all.sh`: one slot checks all rewriting crates and the Puzzle 2D adapter with `--keep-going` and prints only errors. Use it instead of `schema/build.sh` and `editor/build.sh` until everything compiles, then run the tests.

## Deployable site (24 Dec, 07:00)

- The user wants a static build in `/Users/ueli/Documents/rewrite.semio-tech.com` (GitHub Pages, branch `⛳wip`, `CNAME` present). They commit and deploy it themselves: do not commit or push there.
- Path: `check-all.sh` (crates, emitter, component), start `trinity-rewriting-react` once (stages session, engines, support), test, then `repo 🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📜️script.ts build trinity-rewriting react <prototype|release>`, copy its output, serve the copy from a plain static server and test it. The bundler writes `index.html`, `404.html` and `.nojekyll` itself. No cross-origin isolation headers needed.
- `.cache/b/p/m` is the mount point of a disk image; empty means not mounted.
- Account usage was 88% of the weekly limit at 05:39, reset 30 December: few turns, no extra agents.
- The derive session holds its fix until the site is exported. GIS withdrew its waiting jobs for us (06:57) and builds the emitter only if we do not.
