# Crate size gate: audit correction and fixes

## The real gate and the corrected audit

The gate ("source boundary exceeded", `source.boundary-exceeded`) lives in `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts` (`admitOnceV1`). It differs from `crate-size-audit.py` in four ways:

1. It measures **per compilation unit** (library, bin, test) with the actual `rustc --print cfg` (and `--test` for test units) plus the feature cfg, through `readRustSourceClosureV1` (`📥️source/🟦️.ts`). `cfg(test)` modules and `include_str!` inside them are not counted for library units.
2. It counts three limits: files, bytes **and active lines** (`maxActiveLines`, default 4000). The python audit ignored lines.
3. It counts files as source inputs plus generated files of build-script crates.
4. Limits come from `⚡️caching/🔣️policy.json` `unitLimits` per (package, kind), else 32 files / 262144 bytes / 4000 lines.

`crate-size-gate-audit.mjs` (this folder) runs the real `readRustSourceClosureV1` under node on every library, bin (and optionally test) unit in the dependency closure of `semio-framework-repo-cli`, with the host cfg and default features. Usage: `node crate-size-gate-audit.mjs [<crate dir> [library,bin,test]]` from the repo root; `DETAIL=<package>` lists the closure files, `ALL=<regexp>` prints the matching crates even when fine. It replaces `crate-size-audit.py`.

Result of the corrected audit before the fixes: **0 units over the limit** in the repo-cli closure (library + bin). The five crates the python audit named were mostly false positives (`repo-mcp` has an authored 655360 byte / 5000 line limit; `build-graph` is at 176 KB and 1793 lines). But **17 units were within 10 % of a limit** (the fleet-status and graph-producer fixes had only cleared the crates refused so far), and the install would trip on them with the next edit. All are fixed.

## Result (measured with the real closure reader)

| crate | before | after |
| --- | --- | --- |
| agent-sessions | 253462 B (96.7 %) | 130350 B |
| capacity-ledger | 248585 B (94.8 %) | 125473 B |
| repo-graph-generation-reader | 256486 B (97.8 %) | 226508 B (86.4 %) |
| repo-dashboard-terminal | 254052 B (96.9 %), 3996 lines (99.9 %) | 224480 B (85.6 %), 3547 lines (88.7 %) |
| repo-library-build-unit-planner | 253232 B (96.6 %) | 196406 B (74.9 %) |
| repo-test-file-plan | 251721 B (96.0 %) | 157547 B (60.1 %) |
| repo-cli-help-catalogue | 250135 B (95.4 %) | 224359 B (85.6 %) |
| repo-schema-parsers | 245915 B (93.8 %) | 195680 B (74.6 %) |
| repo-dashboard-fleet | 241763 B (92.2 %) | 216896 B (82.7 %) |
| repo-build-catalogue | 240645 B (91.8 %) | 214904 B (82.0 %) |
| repo-commit | 31/32 files (96.9 %) | 20/32 files |
| repo-tickets | 3718 lines (92.9 %) | 2461 lines |
| repo-mcp | 4597/5000 lines (91.9 %) | 3625/5000 lines |
| repo-library-build-graph (named, not near) | 176 KB | unchanged |

No limit was raised. Final audit: **0 over, 0 near** for library and bin units in the repo-cli closure (191 units). Test targets: `repo-graph-producer` `inference-vectors` (502 KB) and `repo-doctor` `oracle` (498 KB) integration tests are over the default 262144, which only `cargo test` compiles, never the install; left as they are.

## Fixes

Runtime subsets (generator `🟦️.ts`, checked-in `🔣️.json`, test proving equality; generators run with `bun 🟦️.ts`):

- Shared helper `🧰️framework/🔨️modules/🧬️schema/🗜️runtime-subset/🟦️.ts`: `definitionClosureV1` (roots plus everything reachable through `#/definitions/Name`), `referencedDefinitionsV1`, `runtimeSubsetTextV1`.
- Host capacity schema (138 KB) to 15 KB for `agent-sessions` and `capacity-ledger`: `🌡️host-capacity/🧬️schema/🗜️runtime`, test `🌡️host-capacity/🧪️tests/🗜️runtime` (also proves the Rust cores read only carried definitions).
- Generation schema (54 KB) to 24 KB plus the SHA-256 of the full text for `graph-generation-reader`: `🕰️generations/🧬️schema/🗜️runtime`; `verdict.rs` derives its law digest from that SHA instead of hashing the embedded text.
- Tool registry (95 KB) to size, SHA-256 and tool ids for `test-file-plan`: `🏃️process/🧰️tools/🗜️runtime`; `suites/🧰️tools/🦀️.rs` proves the live registry is the built one by digest.
- Fleet dashboard schema (21 KB) to the four definitions the model reads: `🎛️dashboard/🧬️schema/📊️fleet/🗜️runtime`.
- Metrics catalogue (27 KB) to its compact metric rows: `📈️metrics/📇️catalogue/🗜️runtime`.
- Operation catalogue (233 KB) to its compact form (208 KB, every text kept) for `build-catalogue` and `cli-help-catalogue`: `⚙️operations/🗜️runtime`; the `catalogue.rs` test now compares parsed documents.

Splits along the taxonomy (new crates, re-exported by the old crate so no client changes):

- `semio-framework-repo-library-build-unit-inventory` (`🧩️units/📁️inventory`), re-exported as `source_inventory` by the unit planner (fold table 38 KB moved out).
- `semio-framework-repo-schema-parsers-unowned` (`🪞️parser-projection/🧱️unowned`), re-exported as `unowned`.
- `semio-framework-repo-commit-core` (`📝️commit/🧱️core`: texts, git, bundle-model, metrics), re-exported by name.
- `semio-framework-repo-tickets-core` (`🎫️tickets/🧱️core`: errors, ids, codec, store, ports), glob re-exported.
- `semio-framework-repo-mcp-wire` (`🔌️mcp/🪢️wire`: digest-and-json, protocol, event-log), glob re-exported; `pub(super)` members became `pub`.
- `semio-framework-repo-dashboard-terminal-fleet-view` (`🖥️terminal/👁️fleet-view`): the pure Fleet text; the pane `Filter` implements the new `RowFilter` trait.

Workspace registration: root `Cargo.toml` members and `📋️build-owners.json` (owners of crates that had an entry) for the new crates; `Cargo.lock` was updated by cargo.

## Verification

- `cargo check --tests` passes for all 19 touched or new crates (the recipe with `t3`/`t3/b`).
- `bun test` on the 6 new subset tests: 15 pass.
- `cargo check -p semio-framework-repo-cli` stops on one error that is not from this work: `semio_framework_repo_cargo_lanes::Acquire` is missing the fields `capacity_bytes` and `ledger` at `📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🦀️.rs:218` (another agent's in-progress edit). It is the only error in repo-cli; none comes from the files changed here.
- Not run: the Rust unit tests (`cargo test`) of the touched crates; only their compilation.
