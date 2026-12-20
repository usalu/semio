# CLI library-test source ownership candidates

Read-only review, 2026-12-20. The reported old advisory count was 21,065 authored lines against 20,000, so a net reduction above 1,065 is required for that exact observed source. Live files are replicated and may have moved since that observation. No Cargo or source-counter workload was started.

Rank first: replace direct `#[path]` mounts with the already existing producer crate dependencies, keeping the CLI's module aliases/reexports and dispatch paths. The current CLI root still mounts each of the following original files even though each directory owns a Cargo package:

| Owner and current source | Physical lines, including its test module | Direct CLI inward references found |
| --- | ---: | --- |
| `📚️library/🏗️build/🚉️land/🗃️staging/⌨️command/🦀️.rs` | 359 | None; already a CLI manifest dependency |
| `📚️library/🏗️build/🦀️test-rust/⌨️command/🦀️.rs` | 236 | None; uses launcher-context, run-record and test-runner crates |
| `🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🛰️ensure/🦀️.rs` and `🧪️tests/🦀️.rs` | 238 + 118 | None in these files; the nested atomic-write module is also separately mounted by the CLI and should not be counted as removed |
| `📚️library/🏗️build/🦀️rust-change/⌨️command/🦀️.rs` | 181 | None; uses external launcher-context and run-record |
| `📚️library/🏗️build/🚉️land/📋️status/⌨️command/🦀️.rs` | 64 | None found |

Together these five owners contain 1,196 physical lines including the explicit mesh tests. This is a raw upper bound on lines removable from the CLI closure, not the exact cfg-inclusive active-source count: cfg can remove lines, shared nested modules can remain, and alias or wiring lines add back. It is also not a claim that the count has already dropped. Count each actual crate's test and production closures with the existing owner after wiring; preserve its tests under that crate's real test harness, preserve public names and verify no dependency cycle or test-selector assumptions. The land-stage package is already listed in the CLI manifest but remains directly mounted, so it is the cleanest first conversion. Inspect current source immediately before changes because peers are editing it.

Rank second: the single cohesive build-query command owner `📚️library/🏗️build/🗂️queries/🦀️.rs` and its five mounted files `current_plan.rs`, `pinned_inputs.rs`, `input_glob.rs`, `task_keys.rs`, and `task_plan_reply.rs` contain 1,436 physical lines including test blocks. It is large enough in raw form but has inward CLI links to run record, script runtime, version, capacity and graph reset, plus `OUT_DIR`-generated catalogue resources. Moving it as a naive dependency would create a cycle or lose generated-output custody. Its existing graph and build-query-catalogues crates are lower-level owners, not drop-in owners for the whole command. A clean split needs explicit domain-owned dependencies and generator ownership, without changing public routes.

The exact requested cfg-inclusive removal count is not established by physical-line inspection. The compiler source counter filters by target cfg and counts selected source text; a targeted Limits/counter run under the real target and test configuration is needed before claiming the 20,000 gate will pass. The local release is separately on a captured cut and cannot acquire these later edits.

## Implemented standalone mounts

The five direct mounts now use their existing crate aliases in `⌨️cli/🧭️repo-cli/🦀️.rs`; public aliases remain public for mesh, both land commands and rust-change, while the internal test-rust alias remains internal. The CLI manifest adds the existing mesh and test-rust packages. The other three direct dependencies and all five CLI lock entries already existed; no Cargo.lock or workspace edit was needed. A bounded independent Python TOML check verified each alias, manifest path/package identity, direct lock edge and absence of a direct CLI dependency in those five manifests (`20261220T065100648Z-75602-hg34ma`).

The current authored Limits source counter returned host CLI library **15,137/18,500** and library test **19,861/20,000** (`20261220T065041350Z-75178-a2h3rk`). The earlier host library test observation was 21,065, a net difference of 1,204; shared files may have changed between observations, so it is not an isolated attribution. This remains an authored source advisory with generated obligations deferred. The exact existing selector suite must follow its owner crate, and cross-platform/compiled behavior remains unverified.

`repo tools exec --light cargo -- metadata --offline --locked --format-version=1 --no-deps` exited 0 (`20261220T064941109Z-74077-a9vq84`), proving metadata parses and workspace membership, not Rust compilation or full dependency resolution. The older installed `repo limits` binary reported nine stale-lock advisories for other CLI dependencies; no lock entries were removed in this task. The active release uses a prior immutable cut.

## Generated input envelope

The post-compile generated-source verifier adds generated Rust lines to authored lines. For the live CLI, `build-verbs.rs` has 158 emitted rows from the current command registry and operation catalogue. The estimate includes one conservative trailing line for the verifier's split. `scenario-options.rs` contributes two additional lines. The localized `build-help.rs` is already owned by the separate native help-data crate. Applied to the previously measured 19,861 authored test lines, the two actual CLI debts yield a conservative 20,022 against the 20,000 limit. An installed compile witness is still needed for the exact generated input receipts.
