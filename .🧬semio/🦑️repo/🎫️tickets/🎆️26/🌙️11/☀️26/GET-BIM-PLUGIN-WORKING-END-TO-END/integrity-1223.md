# 🧮️ Integrity pass of `~/.frz/features1223-r1` (2026-12-23)

Mechanical checks only. **Nothing was compiled or tested.** Another agent was editing the copy at the same time.

## Checked, clean at the last run
- Path dependencies (name, `testkit`/feature references), `workspace = true` entries, `#[path]`/`include_str!` mounts (closure reader, `wasm32-wasip2`, default / testkit / test).
- Every `semio_…` crate referenced by a crate's compiled sources is declared (339 crates).
- Workspace members and `📜️script.ts` packages; no non-dev cycle. The bridge is its own workspace, so it is in neither list.
- Conflict markers; `rustfmt` parse of all Rust files (files edited afterwards re-checked); 340 `Cargo.toml` with python `tomllib` (ramp-runs parses).
- `ModelMutation`: Rust, TS and GraphQL each have 274 members; GraphQL parses, TS transpiles.

## Fixed
- Members +5 (`export-commands`, `ifc-styles`, `ifc-quantity-check`, `sheets-dxf`, `calculated-columns`); script list +13.
- Missing dependencies: `export-commands` → `underlay-commands`, `inferences-core` → `graph-plan`.
- `hubs`: `use semio_framework_pack::…` → `use pack::…` (the library name; the live tree has the same line).
- Dev dependencies on a non-existent `testkit` feature of `terrain` and `georeference` removed.
- 11 workset and design-option mutations added to the TS and GraphQL unions, payloads in `🧬️mutations/🧭️design-options/🟦️.ts`.
- `coordination` (test 4433 lines): new crate `-gestures-drafting` (`✏️editor/🧵️gestures/🖋️drafting`) mounts the `site` and `drafted` tools; the paths in `🧵️gestures/🦀️.rs` follow. Now 3911.
- `move-storey` (test 4032): the viewports tests are mounted by `-gestures`. Now 3801.
- The coordination split of `bim-1223e` (commands into `commands-core`) is already in r1; the excess came from the feature's gesture tools.

## Open: still over 262,144 bytes / 32 files / 4000 lines
| Crate | lib (B / F / L) | test (B / F / L) |
| --- | --- | --- |
| `plan-linework` | **266,425 / 32 / 4760** | 308,648 / 35 / 5472 |
| `dispatch-context` | within | 350,743 / 33 / 5860 |
| `v1` | within | 362,535 / 20 / 5250 |
| `gestures-tests` | within | 335,262 / 32 / 5549 |
| `incremental-tests` | within | 278,931 / 20 / 4452 |
| `viewer` | within | 245,201 / 16 / 4125 |

- **`plan-linework` blocks a lib build.** Live splits it into `plan-drawing` (`🗺️plan-linework/🖍️drawing`: plan linework values and storey plan drawing) below `plan-linework`. r1 has no `plan-drawing`: it still mounts all of that in `plan-linework`, plus 1223e's underlay renderer. Not copied and not split differently, so the live merge does not meet a second cut; merge live's split, then re-measure.
- `viewer` went over during the last run, after concurrent edits (another agent); not split.
- The other four test-only excesses also occur in the `bim-1223e` or live copies (`dispatch-context`, `v1`, `gestures-tests`, `incremental-tests`); left.
- `Cargo.lock` and `📋️build-owners.json` need the new crates (`-gestures-drafting`, `-export-commands`).

Scripts: `integrity-1223.ts` (checks and sizes), `toml-1223.py`, `union-1223.py`, `gql-1223.ts`; one-shot edits `fix-integrity-1223.py`, `split-integrity-1223.py`, `devdeps-integrity-1223.py`, `unions-fix-1223.py`. Logs: `integrity-1223*.log` (generated, deletable).
