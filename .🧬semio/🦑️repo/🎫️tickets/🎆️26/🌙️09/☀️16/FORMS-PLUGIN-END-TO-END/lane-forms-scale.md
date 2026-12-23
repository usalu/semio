# Lane forms-scale

`S` = `✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any`, `E` = `S/✏️editor`.

## Fixtures and laws
- `S/🧬️schema/🧪️tests/🐘️scale/🧫️fixtures/🔣️.json`: 100 pages × 20 questions, and 10,000 responses, with expected counts. Nothing large is checked in.
- `…/🐘️scale/🏭️generator/{🟦️.ts,🦀️.rs}`: deterministic generators.
- `…/🐘️scale/🟦️.ts`: 6 laws (generators, step change, keystroke validation, commit, repeat/retract, statistics one response per step). Oracles: fast-json-patch, d3-array. **Not registered** in `📜️script.ts`/`project.json` (test-registration).
- `…/🐘️scale/🦀️.rs`: 6 laws, mounted from `S/🧬️schema/🔺️diff/🦀️.rs` (diff crate). Full recomputation is the oracle for the incremental identities.
- `E/🎭️modes/📨️responses/🪟️windows/📊️results/🧪️tests/🦀️.rs`: one added test (positions kept at a fixed width).
- `T/scale-response-events.test.ts`: runs the two function-style response event suites under bun.

## Violations fixed
| Operation | Was | Now | Files (owner) |
|---|---|---|---|
| every `forms_steps` call | deep copy of the definition | borrowed slice | `S/🚪️io/💾️binary/📸️snapshot` and its callers (codecs, model, viewer) |
| commit or discard one response | all responses serialized and hashed; snapshot and lists cloned; all responses re-validated | only the moved responses hashed and validated; unchanged parts not cloned | `…/📸️snapshot`, `S/🧬️schema/🔺️diff` (model) |
| field edit | all pages serialized and hashed; every question re-validated | changed pages hashed and validated; page order and id uniqueness still read ids | `…/📸️snapshot`, `🔺️diff`, `S/🧬️schema/📝️definition` (model) |
| store preparation | inverse, diff, apply in one turn | three turns with progress; cancel between them; parked inverse and diff are retired | `E/📬️store-preparation` |
| TS commit event | every stored response re-parsed | only the event's response parsed | `S/🧬️schema/📨️response/🟦️.ts` |
| TS navigation | every page's questions read | only the pages it checks | `S/✍️answering/🟦️.ts` (answering) |
| answer lookup in `step_values` | form-wide scan per question | map of the asked pages, form-wide only for cross-page references | `S/✍️answering/🦀️.rs` (answering) |
| scroll of a sorted or searched responses table, or of the summary | 10,000 positions parsed from JSON and cloned per render | fixed-width `matched` string, only shown rows decoded | `…/📊️results` `🦀️.rs`, `🫧️transient` and its schema (responses) |

`forms_scene_id` is removed. New: `forms_structure_child`, `forms_structure_child_after`, `forms_results_child_after`. The response identity is a sum of per-response digests, so it does not depend on response order.

The Try render's parse of every stored answer was already removed by the answering lane (`step_values`); the laws cover it.

## Still growing with the form or the response count (not fixed)
1. **Builder window** (`E/…/🧱️builder`): each render puts every page and question into one `BlockListScene`. Fixing it needs a block-list contract that sends questions only for the pages in view (block-list host and authoring lanes). This is the largest remaining one.
2. Submit validates the whole form in one turn: linear, but no progress or cancellation.
3. Framework-level: store preparation's apply turn clones the whole snapshot (responses are plain `Vec`s), and every diff apply copies the changed list. Open decodes and validates the whole document in one go.
4. Small linear reads without parsing: page visibility (one condition per page), `effective_values` (walks every question), duplicate-response id compare, the artifact outline's and inspection panel's counts, the interaction topology.
5. Import chunking belongs to the exchange lane and was not looked at.

## What ran
- `ts-tests.sh`: scale 6/6, answering 6/6, report 5/5, response events and submission 2/2. The step-change and commit laws failed before the fixes.
- Rust: see "Rust result" below. The Rust laws were **not executed** (the shared loop runs `cargo check`, not `cargo test`).

## Rust result
Written, **not compiled**. A `rust-check.sh` request is queued behind round 1 of the coordinator's `rust-loop.sh local`, which was still waiting for memory when this was written (more than 450 s). The result goes here when it arrives.
